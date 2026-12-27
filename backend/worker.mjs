// SPDX-License-Identifier: MPL-2.0
import {WorkerEntrypoint} from 'cloudflare:workers';
import {neon} from '@neondatabase/serverless';
import publicKey from '../data/catalog.pub';
import {serve,publish} from './library.mjs';

async function latest(env){
  const sql=neon(env.DATABASE_URL);
  const [row]=await sql`SELECT document FROM library.latest`;
  return row?.document;
}
export default class Library extends WorkerEntrypoint {
  async fetch(request){
    try{return await serve(request,this.env,()=>latest(this.env),publicKey);}
    catch{return new Response('Library operation failed',{status:502});}
  }
  // Private service binding only. The document comes from the read-only Neon view.
  async promote(revision,edition,archive){
    try{
      const result=await publish(this.env,()=>latest(this.env),publicKey,{revision,edition,archive});
      return result.ok?(await result.json()).revision:null;
    }catch{return null;}
  }
}
