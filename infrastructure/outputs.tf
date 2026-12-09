output "cluster_id" {
  description = "For: oci ce cluster create-kubeconfig --cluster-id <this>"
  value       = oci_containerengine_cluster.deoxys.id
}

output "backup_endpoint_url" {
  description = "Goes in endpointURL of the ObjectStore in k8s/postgresql.yaml"
  value       = "https://${data.oci_objectstorage_namespace.ns.namespace}.compat.objectstorage.ap-sydney-1.oraclecloud.com"
}
