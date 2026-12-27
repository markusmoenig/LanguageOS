// SPDX-License-Identifier: MPL-2.0
import {neon} from '@neondatabase/serverless';
import publicKey from '../data/catalog.pub';
import {serve} from './library.mjs';

export default {
  async fetch(request,env) {
    try {
      return await serve(request, env, async () => {
        const sql = neon(env.DATABASE_URL);
        const [row] = await sql`SELECT document FROM library.latest`;
        return row?.document;
      }, publicKey);
    } catch {
      // Provider errors may include private connection details.
      return new Response('Library operation failed', {status:502});
    }
  }
};
