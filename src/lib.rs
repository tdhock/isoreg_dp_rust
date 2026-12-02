pub fn isoreg_dp(data_vec: &[f64], cluster_size_vec: &mut [i32], cluster_mean_vec: &mut [f64]) {
  let mut n_clusters = 0;
  for i in 0..data_vec.len() {
    let mut samples = 1;
    let mut total = data_vec[i];
    if !total.is_finite() {
      panic!("input data must be finite");
    }
    let mut mean = total;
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
  for i in n_clusters..data_vec.len() {
    cluster_size_vec[i] = 0;
    cluster_mean_vec[i] = f64::INFINITY;
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn in4_out4() {
    let num_data: Vec<f64> = vec![1., 2., 3., 4.];
    let mut cluster_size_vec = vec![0; num_data.len()];
    let mut cluster_mean_vec = vec![f64::INFINITY; num_data.len()];
    isoreg_dp(&num_data, &mut cluster_size_vec, &mut cluster_mean_vec);
    assert_eq!(cluster_size_vec, vec![1,1,1,1]);
    assert_eq!(cluster_mean_vec, num_data);
  }
  #[test]
  fn in4_out3() {
    let num_data: Vec<f64> = vec![1., 2., 4., 3.];
    let mut cluster_size_vec = vec![0; num_data.len()];
    let mut cluster_mean_vec = vec![f64::INFINITY; num_data.len()];
    isoreg_dp(&num_data, &mut cluster_size_vec, &mut cluster_mean_vec);
    assert_eq!(cluster_size_vec, vec![1, 1, 2, 0]);
    assert_eq!(cluster_mean_vec, vec![1., 2., 3.5, f64::INFINITY]);
  }
  #[test]
  fn in4_out1() {
    let num_data: Vec<f64> = vec![1., 2., 0., -3.];
    let mut cluster_size_vec = vec![0; num_data.len()];
    let mut cluster_mean_vec = vec![f64::INFINITY; num_data.len()];
    isoreg_dp(&num_data, &mut cluster_size_vec, &mut cluster_mean_vec);
    assert_eq!(cluster_size_vec, vec![4, 0, 0, 0]);
    assert_eq!(cluster_mean_vec, vec![0., f64::INFINITY, f64::INFINITY, f64::INFINITY]);
  }
  #[test]
  #[should_panic(expected = "input data must be finite")]
  fn in4_panic() {
    let num_data: Vec<f64> = vec![1., 2., 4., f64::INFINITY];
    let mut cluster_size_vec = vec![0; num_data.len()];
    let mut cluster_mean_vec = vec![f64::INFINITY; num_data.len()];
    isoreg_dp(&num_data, &mut cluster_size_vec, &mut cluster_mean_vec);
  }
}
