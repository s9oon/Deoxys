terraform {
  required_providers {
    oci = {
      source  = "oracle/oci"
      version = "~> 9.16.0"
    }
  }
}

# Auth and region come from ~/.oci/config (API signing key, region ap-sydney-1)
provider "oci" {
  config_file_profile = "DEFAULT"
}

data "oci_identity_availability_domains" "ads" {
  compartment_id = var.compartment_ocid
}

# ---------------------------------------------------------------------------
# Network: public subnets for the Kubernetes API and load balancers,
# a private subnet for the worker nodes (outbound only, through NAT)
# ---------------------------------------------------------------------------

resource "oci_core_vcn" "deoxys" {
  compartment_id = var.compartment_ocid
  display_name   = "deoxys"
  cidr_blocks    = ["10.0.0.0/16"]
  dns_label      = "deoxys"
}

resource "oci_core_internet_gateway" "deoxys" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-igw"
}

resource "oci_core_nat_gateway" "deoxys" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-nat"
}

# Lets nodes reach OCI services (registry, object storage) without the internet
data "oci_core_services" "all" {
  filter {
    name   = "name"
    values = ["All .* Services In Oracle Services Network"]
    regex  = true
  }
}

resource "oci_core_service_gateway" "deoxys" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-sgw"
  services {
    service_id = data.oci_core_services.all.services[0].id
  }
}

resource "oci_core_route_table" "public" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-public"
  route_rules {
    destination       = "0.0.0.0/0"
    network_entity_id = oci_core_internet_gateway.deoxys.id
  }
}

resource "oci_core_route_table" "private" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-private"
  route_rules {
    destination       = "0.0.0.0/0"
    network_entity_id = oci_core_nat_gateway.deoxys.id
  }
  route_rules {
    destination       = data.oci_core_services.all.services[0].cidr_block
    destination_type  = "SERVICE_CIDR_BLOCK"
    network_entity_id = oci_core_service_gateway.deoxys.id
  }
}

# Everything inside the VCN may talk to everything else; all outbound allowed
resource "oci_core_security_list" "internal" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-internal"
  egress_security_rules {
    destination = "0.0.0.0/0"
    protocol    = "all"
  }
  ingress_security_rules {
    source   = "10.0.0.0/16"
    protocol = "all"
  }
  # Path MTU discovery
  ingress_security_rules {
    source   = "0.0.0.0/0"
    protocol = "1" # ICMP
    icmp_options {
      type = 3
      code = 4
    }
  }
}

# Open to the internet: kubectl (6443) and the app's load balancer (80, 443)
resource "oci_core_security_list" "public" {
  compartment_id = var.compartment_ocid
  vcn_id         = oci_core_vcn.deoxys.id
  display_name   = "deoxys-public"
  dynamic "ingress_security_rules" {
    for_each = [6443, 80, 443]
    content {
      source   = "0.0.0.0/0"
      protocol = "6" # TCP
      tcp_options {
        min = ingress_security_rules.value
        max = ingress_security_rules.value
      }
    }
  }
}

resource "oci_core_subnet" "api" {
  compartment_id    = var.compartment_ocid
  vcn_id            = oci_core_vcn.deoxys.id
  display_name      = "deoxys-api"
  cidr_block        = "10.0.0.0/28"
  dns_label         = "api"
  route_table_id    = oci_core_route_table.public.id
  security_list_ids = [oci_core_security_list.internal.id, oci_core_security_list.public.id]
}

resource "oci_core_subnet" "lb" {
  compartment_id    = var.compartment_ocid
  vcn_id            = oci_core_vcn.deoxys.id
  display_name      = "deoxys-lb"
  cidr_block        = "10.0.20.0/24"
  dns_label         = "lb"
  route_table_id    = oci_core_route_table.public.id
  security_list_ids = [oci_core_security_list.internal.id, oci_core_security_list.public.id]
}

resource "oci_core_subnet" "nodes" {
  compartment_id             = var.compartment_ocid
  vcn_id                     = oci_core_vcn.deoxys.id
  display_name               = "deoxys-nodes"
  cidr_block                 = "10.0.10.0/24"
  dns_label                  = "nodes"
  prohibit_public_ip_on_vnic = true
  route_table_id             = oci_core_route_table.private.id
  security_list_ids          = [oci_core_security_list.internal.id]
}

# ---------------------------------------------------------------------------
# Kubernetes (OKE): Basic cluster, two Ampere A1 nodes splitting the
# Always Free allowance (2 OCPUs, 12 GB total)
# ---------------------------------------------------------------------------

resource "oci_containerengine_cluster" "deoxys" {
  compartment_id     = var.compartment_ocid
  name               = "deoxys"
  kubernetes_version = var.kubernetes_version
  vcn_id             = oci_core_vcn.deoxys.id
  type               = "BASIC_CLUSTER"

  cluster_pod_network_options {
    cni_type = "FLANNEL_OVERLAY"
  }

  endpoint_config {
    is_public_ip_enabled = true
    subnet_id            = oci_core_subnet.api.id
  }

  options {
    service_lb_subnet_ids = [oci_core_subnet.lb.id]
  }
}

# Latest OKE Oracle Linux image for ARM at this Kubernetes version
data "oci_containerengine_node_pool_option" "a1" {
  node_pool_option_id   = "all"
  compartment_id        = var.compartment_ocid
  node_pool_k8s_version = var.kubernetes_version
  node_pool_os_arch     = "AARCH64"
}

locals {
  node_image_id = [
    for s in data.oci_containerengine_node_pool_option.a1.sources : s.image_id
    if length(regexall("aarch64", s.source_name)) > 0 && length(regexall("GPU", s.source_name)) == 0
  ][0]
}

resource "oci_containerengine_node_pool" "a1" {
  compartment_id     = var.compartment_ocid
  cluster_id         = oci_containerengine_cluster.deoxys.id
  name               = "a1"
  kubernetes_version = var.kubernetes_version
  node_shape         = "VM.Standard.A1.Flex"

  node_shape_config {
    ocpus         = 1
    memory_in_gbs = 6
  }

  node_source_details {
    source_type             = "IMAGE"
    image_id                = local.node_image_id
    boot_volume_size_in_gbs = 50
  }

  node_config_details {
    size = 2
    placement_configs {
      availability_domain = data.oci_identity_availability_domains.ads.availability_domains[0].name
      subnet_id           = oci_core_subnet.nodes.id
    }
  }
}

# ---------------------------------------------------------------------------
# Object Storage: private bucket for the Postgres backups (Barman plugin)
# ---------------------------------------------------------------------------

data "oci_objectstorage_namespace" "ns" {
  compartment_id = var.compartment_ocid
}

resource "oci_objectstorage_bucket" "backups" {
  compartment_id = var.compartment_ocid
  namespace      = data.oci_objectstorage_namespace.ns.namespace
  name           = "deoxys-backups"
  access_type    = "NoPublicAccess"
}
