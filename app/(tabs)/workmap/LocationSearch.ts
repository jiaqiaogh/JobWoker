import * as Location from 'expo-location';
import { Platform } from 'react-native';
import type { Region } from 'react-native-maps';
import { stateRegions } from './data/stateRegions';

const english='California|Alabama|Alaska|Arizona|Arkansas|Colorado|Connecticut|Delaware|Florida|Georgia|Hawaii|Idaho|Illinois|Indiana|Iowa|Kansas|Kentucky|Louisiana|Maine|Maryland|Massachusetts|Michigan|Minnesota|Mississippi|Missouri|Montana|Nebraska|Nevada|New Hampshire|New Jersey|New Mexico|New York|North Carolina|North Dakota|Ohio|Oklahoma|Oregon|Pennsylvania|Rhode Island|South Carolina|South Dakota|Tennessee|Texas|Utah|Vermont|Virginia|Washington|West Virginia|Wisconsin|Wyoming'.split('|');
const codes='CA AL AK AZ AR CO CT DE FL GA HI ID IL IN IA KS KY LA ME MD MA MI MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY'.split(' ');
const normalize=(s:string|null|undefined)=>(s||'').trim().toLowerCase();
const aliases:Record<string,string>={
  '罗兰岗':'Rowland Heights','罗兰高地':'Rowland Heights','洛杉矶':'Los Angeles',
  '尔湾':'Irvine','法拉盛':'Flushing','休斯顿':'Houston','拉斯维加斯':'Las Vegas',
  '旧金山':'San Francisco','圣地亚哥':'San Diego','圣何塞':'San Jose',
  '纽约市':'New York City','芝加哥':'Chicago','西雅图':'Seattle','波士顿':'Boston',
  '迈阿密':'Miami','达拉斯':'Dallas','费城':'Philadelphia','亚特兰大':'Atlanta',
  '丹佛':'Denver','凤凰城':'Phoenix','波特兰':'Portland','法戈':'Fargo'
};
export type LocationMatch={name:string;state:string;region:Region};
export async function searchLocation(input:string):Promise<LocationMatch[]>{
  const query=input.trim();
  if(!query)return [];
  const key=normalize(query);
  const states=stateRegions.map((s,i)=>({...s,english:english[i],code:codes[i]}));
  const direct=states.find(s=>[s.name,s.english,s.code].some(n=>normalize(n)===key));
  if(direct)return [{name:direct.english,state:direct.name,region:direct.region}];
  if(Platform.OS==='android'){
    const permission=await Location.requestForegroundPermissionsAsync();
    if(!permission.granted)throw new Error('地名搜索需要定位权限');
  }
  const name=aliases[query]||query;
  const points=await Location.geocodeAsync(name+', United States');
  const matches:LocationMatch[]=[];
  for(const point of points){
    const addresses=await Location.reverseGeocodeAsync(point);
    for(const address of addresses){
      if(address.isoCountryCode?.toUpperCase()!=='US')continue;
      const state=states.find(s=>[s.name,s.english,s.code].some(n=>normalize(n)===normalize(address.region)));
      if(!state)continue;
      if(![address.city,address.district,address.subregion,address.name].some(n=>normalize(n)===normalize(name)||normalize(n)===key))continue;
      if(matches.some(m=>m.state===state.name&&Math.abs(m.region.latitude-point.latitude)<0.05&&Math.abs(m.region.longitude-point.longitude)<0.05))continue;
      matches.push({name,state:state.name,region:{latitude:point.latitude,longitude:point.longitude,latitudeDelta:0.12,longitudeDelta:0.12}});
    }
  }
  return matches;
}
