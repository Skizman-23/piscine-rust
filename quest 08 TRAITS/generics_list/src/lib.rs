#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {   
    pub fn new() -> Self {
      List{head:None}
    }

    pub fn push(&mut self, value: T) { // fill in `value`'s type!
        let next=self.head.take().map(Box::new);
        self.head=Some(Node{value,next});
    }

    pub fn pop(&mut self) {
      if let Some(nod)=self.head.take(){
        self.head=nod.next.map(|b|*b);
      }
    }

pub fn len(&self) -> usize {
    let mut count = 0;
    let mut cu = self.head.as_ref();
    while let Some(node) = cu {
        count += 1;
        cu = node.next.as_deref();
    }
    count
}
}