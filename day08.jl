# This program is a failed attempt to invert Day 8's generating function with
# a neural network. Apparently ANNs are not well-suited to this task due to
# the noisiness of the function.

function generate_indices(seed, limit)
    password = collect(seed)
    n = 1
    while length(password) < limit
        a = n
        b = 2 * n - 1
        for i ∈ reverse(a:b)
            push!(password, password[i])
        end
        n += 1
    end
    password
end

seed_length = 5
n_samples = 5000

data = generate_indices(1:seed_length, 1000)

using Flux: train!

predict = Chain(
    Dense(1 => 128, relu),
    Dense(128 => 128, relu),
    Dense(128 => 128, relu),
    Dense(128 => seed_length)
)

x = reshape(1:n_samples, (1, n_samples))
x = Float32.(x) ./ maximum(x)
indices = generate_indices(1:seed_length, n_samples)
y = stack([indices[i:(i+seed_length-1)] for i in 1:n_samples])

loader = Flux.DataLoader((x, y); batchsize=64, shuffle=true)
loss(m, x, y) = Flux.mse(m(x), y)

# opt = Descent()
opt = Flux.setup(Adam(1f-2), predict)

data = [(x, y)]

for epoch in 1:200
    train!(loss, predict, loader, opt)
end

loss(predict, x, y) # Loss stops changing after just a few epochs.