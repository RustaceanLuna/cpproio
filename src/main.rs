use cpproio::{LineSource, Source, arr, input};

fn main() {
    let mut source = LineSource::new(std::io::stdin().lock());
    input! {
        &mut source,
        dyn a: arr!(i32; 1),
    }

    dbg!(&a);
}
