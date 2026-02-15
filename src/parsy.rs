




pub struct Parsy<'a>{
    pub data: &'a str,
    pub pos: usize,
}



impl<'a> Parsy<'a> {

    pub fn new<S:AsRef<str>> (data: &'a S) -> Self{
        Parsy{
            data: data.as_ref(),
            pos: 0,
        }
    }
}
