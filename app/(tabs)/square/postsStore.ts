export type SquarePost={
    id:number;
    userName:string;
    avatar:string;
    category:string;
    meta:string;
    title:string;
    body:string;
    location:string;
    rightText:string;
    price?:boolean;
    contact?:string;
  };
  
  let posts:SquarePost[]=[];
  
  export function getPosts(){
    return posts;
  }
  
  export function addPost(post:SquarePost){
    posts=[
      post,
      ...posts
    ];
  }

export function matchesPost(post:SquarePost,keyword:string){
  return !keyword || [post.title,post.body,post.location,post.userName,post.category,post.rightText].some(value=>value.toLowerCase().includes(keyword));
}
