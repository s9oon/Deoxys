variable "compartment_ocid" {
  description = "Compartment for everything. The tenancy OCID (root compartment) is fine: the tenancy= line in ~/.oci/config."
  type        = string
}

variable "kubernetes_version" {
  description = "OKE Kubernetes version for the cluster and node pool."
  type        = string
  default     = "v1.37.1"
}
