// Three tools in one extension. The one in the middle can't start.
import type {ExtensionContext} from 'vscode'
import {installAll} from '../../editor.ts'
import {tool} from '../toy/adapter.ts'

export const toy = tool('toy', 'Toy', '.toy'), tin = tool('tin', 'Tin', '.tin')
const bad = {...tool('bad', 'Bad', '.bad').adapter, commands() { throw Error('Bad has nothing to start with.') }}

export const activate = async (context: ExtensionContext) => ({failed: await installAll(context, [toy.adapter, bad, tin.adapter])})
