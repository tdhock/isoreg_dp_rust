pub fn isoreg_dp(data_vec: &[f64], cluster_size_vec: &mut [i32], cluster_mean_vec: &mut [f64]) {
    let mut n_clusters = 0;
    for i in 0..data_vec.len() {
	let mut samples = 1;
	let mut total = data_vec[i];
	let mut mean = data_vec[i];
	while n_clusters > 0 && mean <= cluster_mean_vec[n_clusters-1] {
	    let csize = cluster_size_vec[n_clusters-1];
	    samples += csize;
	    total += (csize as f64)*cluster_mean_vec[n_clusters-1];
	    mean = total/(samples as f64);
	    n_clusters -= 1;
	}
	n_clusters += 1;
	cluster_size_vec[n_clusters-1] = samples;
	cluster_mean_vec[n_clusters-1] = mean;
    }
}
