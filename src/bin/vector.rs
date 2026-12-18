

fn main() {

    let v1: Vec<i32> = Vec::new();

    let v2: Vec<i32> = vec![1,2,3,4,5,6,7,8,9];

    let v3 = vec![12;12];

    let squares: Vec<i32> = (1..=5).map(|x| x * x).collect();
    

    let mut v = Vec::new();

    // Push adds to the end
    v.push(10);
    v.push(20);
    v.push(30);

    // Pop removes and returns the last element
    let last = v.pop(); // Some(30)

    // Insert at an index (shifts elements right)
    v.insert(0, 5); // [5, 10, 20]

    // Remove at an index (shifts elements left)
    let removed = v.remove(1); // 10, v = [5, 20]

    // Update by index (panics if out of bounds)
    v[0] = 99;

    // Safe update with get_mut
    if let Some(x) = v.get_mut(0) {
     *x += 1;
    }

    // Append another vector
    let mut other = vec![7, 8];
    v.append(&mut other); // other becomes empty

    // Extend with an iterator
    v.extend([100, 200, 300]);

    // Clear all elements
    v.clear();
}