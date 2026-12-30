#L Exemplo Canonico: Integracao Poliglota Real com CUDA (NVIDIA nvcc + Kernel GPU)
use LowLevelStdLib as Low

foreign "cuda" {
      #include <stdint.h>
      #include <cuda_runtime.h>
      #ifdef _WIN32
      #define _FLUX_CUDA_EXP __declspec(dllexport)
      #else
      #define _FLUX_CUDA_EXP
      #endif

      __global__ void _flux_k_mul_add(int64_t a, int64_t b, int64_t c, int64_t* out) {
            if (threadIdx.x == 0 && blockIdx.x == 0) {
                  *out = (a * b) + c;
            }
      }

      extern "C" _FLUX_CUDA_EXP int64_t poly_cuda_kernel_mul_add(int64_t a, int64_t b, int64_t c) {
            int dev_cnt = 0;
            if (cudaGetDeviceCount(&dev_cnt) != cudaSuccess || dev_cnt <= 0) {
                  return (a * b) + c;
            }
            int64_t* d_out = nullptr;
            int64_t h_out = 0;
            if (cudaMalloc(&d_out, sizeof(int64_t)) != cudaSuccess) {
                  return (a * b) + c;
            }
            _flux_k_mul_add<<<1, 1>>>(a, b, c, d_out);
            cudaDeviceSynchronize();
            cudaMemcpy(&h_out, d_out, sizeof(int64_t), cudaMemcpyDeviceToHost);
            cudaFree(d_out);
            return h_out;
      }
}

extern "cuda" contract (PolyHelperCudaContract) {
      op polyCudaKernelMulAdd = "poly_cuda_kernel_mul_add" (as int64: a, as int64: b, as int64: c) as int64
}

program (ExampleOfPolyglotCuda) {
      println("==================================================")
      println("  Exemplo: Integracao Poliglota Real (CUDA)       ")
      println("==================================================")

      unsafe {
            mut as int64: r_kern = polyCudaKernelMulAdd(8, 5, 2)
            println("1. foreign CUDA kernel (8 * 5 + 2): " + r_kern)

            mut as int64: r_inl = inline "cuda" (as int64: x = 9, as int64: y = 4) as int64 {
                  return (x * x) + y;
            }
            println("2. inline CUDA (9^2 + 4): " + r_inl)
      }
}
