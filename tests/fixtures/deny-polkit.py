#!/usr/bin/env python3
"""Private-bus denial fixture. Never grants authority; not shipped as a service."""
import gi,json,sys
from pathlib import Path
gi.require_version('Gio','2.0')
from gi.repository import Gio,GLib
connection=Gio.bus_get_sync(Gio.BusType.SYSTEM,None)
xml='''<node><interface name="org.freedesktop.PolicyKit1.Authority"><method name="CheckAuthorization"><arg type="(sa{sv})" direction="in"/><arg type="s" direction="in"/><arg type="a{ss}" direction="in"/><arg type="u" direction="in"/><arg type="s" direction="in"/><arg type="b" direction="out"/><arg type="b" direction="out"/><arg type="a{ss}" direction="out"/></method></interface></node>'''
info=Gio.DBusNodeInfo.new_for_xml(xml).interfaces[0]
def call(conn,sender,path,iface,method,parameters,invocation):
 subject,action,details,flags,cancel=parameters.unpack()
 assert subject[0]=='system-bus-name'
 assert subject[1]['name'].startswith(':')
 assert action=='org.archpulse.package-cache'
 assert flags==1
 Path(sys.argv[1]).write_text(json.dumps({'subject':subject,'action':action,'denied':True}))
 invocation.return_value(GLib.Variant('(bba{ss})',(False,False,{})))
connection.register_object('/org/freedesktop/PolicyKit1/Authority',info,call,None,None)
connection.call_sync('org.freedesktop.DBus','/org/freedesktop/DBus','org.freedesktop.DBus','RequestName',GLib.Variant('(su)',('org.freedesktop.PolicyKit1',0)),GLib.VariantType.new('(u)'),Gio.DBusCallFlags.NONE,5000,None)
GLib.MainLoop().run()
