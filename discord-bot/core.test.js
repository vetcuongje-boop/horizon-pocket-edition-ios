import test from 'node:test';
import assert from 'node:assert/strict';
import {DatabaseSync} from 'node:sqlite';
import {memory,decide,scope} from './core.js';
test('mentions and selective replies',()=>{
 assert.ok(decide('hi',true,6000,1));
 assert.ok(decide('ai biết',false,95000,0));
 assert.ok(!decide('?',false,5000,0));
 assert.ok(!decide('?',false,95000,1));
});
test('bounded isolated memory and deletion',()=>{
 const db=memory(new DatabaseSync(':memory:'));
 const key=scope({guildId:'1',channelId:'2',author:{id:'3'}});
 db.save(key,Array(25).fill('a'));
 assert.equal(db.read(key).length,16);
 assert.deepEqual(db.read('1:2:4'),[]);
 db.forget(key);assert.deepEqual(db.read(key),[]);
});
