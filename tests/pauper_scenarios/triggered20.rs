//! Additional spell costs involving a group, a subtype, or last-known power.
use crate::flows::{apply_raw_and_index, choose_targets, resolve};
use crate::sacrifices::pay_flashback;
use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn call_for_blood_uses_signed_sacrificed_power() {
    for power in [-1, 0, 2, 4] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, "Call for Blood", Zone::Hand);
        let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let action = Action::AnnounceCast { card: spell };
        reject(&mut g, action.clone());
        let creature = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[creature as usize].growth.power = power - 2;
        assert_eq!(stats(&g, creature).0, power);
        act(&mut g, action);
        choose_targets(&mut g, &[Target::Card(victim)]);
        pay_flashback(&mut g, &[creature]);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        g.move_object(creature, Zone::Hand);
        resolve(&mut g);
        if power >= 3 {
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        } else {
            assert_eq!(stats(&g, victim), (3 - power, 3 - power));
            g.begin_step(Step::Cleanup);
            g.finish_cleanup();
            assert_eq!(stats(&g, victim), (3, 3));
        }
    }
}

#[test]
fn graveyard_exile_declarations_check_quantity_type_and_destination() {
    for (name, count) in [("Harvest Pyre", 3), ("Haunting Misery", 2)] {
        let mut g = scenario(P);
        let spell = put(&mut g, P, name, Zone::Hand);
        let victim = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
        let walker = put(&mut g, Q, "Chandra, Flameshaper", Zone::Battlefield);
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 5));
        let a = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
        let b = put(&mut g, P, "Hill Giant", Zone::Graveyard);
        let land = put(&mut g, P, "Island", Zone::Graveyard);
        let foreign = put(&mut g, Q, "Grizzly Bears", Zone::Graveyard);
        act(&mut g, Action::AnnounceCast { card: spell });
        assert_eq!(
            g.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum: count
            }]
        );
        reject(&mut g, Action::ChooseX { value: count + 1 });
        let pyre = name == "Harvest Pyre";
        let target = if pyre {
            Target::Card(victim)
        } else {
            Target::Player(Q)
        };
        let mut zero = g.clone();
        act(&mut zero, Action::ChooseX { value: 0 });
        choose_targets(&mut zero, &[target]);
        pay(&mut zero);
        resolve(&mut zero);
        assert_eq!(zero.object_view(a).zone, Zone::Graveyard);
        assert_eq!(zero.state.players[Q.index()].life, 20);
        assert_eq!(zero.object_view(victim).damage, 0);
        apply_raw_and_index(&mut g, Action::ChooseX { value: count });
        let wrong = if pyre {
            Target::Player(Q)
        } else {
            Target::Card(victim)
        };
        reject(&mut g, Action::ChooseTarget { target: wrong });
        if !pyre {
            let mut redirected = g.clone();
            choose_targets(&mut redirected, &[Target::Card(walker)]);
            pay_flashback(&mut redirected, &[a, b]);
            resolve(&mut redirected);
            assert_eq!(redirected.counter_count(walker, CounterKind::Loyalty), 3);
        }
        choose_targets(&mut g, &[target]);
        pay_flashback(&mut g, &[a, b, land]);
        assert_eq!(g.state.stack.last().unwrap().x, Some(count));
        assert_eq!(g.object_view(a).zone, Zone::Exile);
        assert_eq!(g.object_view(b).zone, Zone::Exile);
        assert_eq!(
            g.object_view(land).zone,
            if pyre { Zone::Exile } else { Zone::Graveyard }
        );
        assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
        resolve(&mut g);
        assert_eq!(g.object_view(victim).damage, if pyre { 3 } else { 0 });
        assert_eq!(g.state.players[Q.index()].life, if pyre { 20 } else { 18 });
    }
}

#[test]
fn foil_needs_an_island_and_another_card_only_on_its_alternative_route() {
    let mut g = scenario(P);
    let threat = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, threat, Some(Target::Player(Q)));
    let spell = put(&mut g, P, "Foil", Zone::Hand);
    let payment = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    let reserve = put(&mut g, P, "Forest", Zone::Hand);
    put(&mut g, Q, "Island", Zone::Hand);
    let alternative = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(spell),
        face: CastFace::Normal,
        cost: ManaCost::ZERO,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut g, alternative.clone());
    let target = Target::Spell(threat);
    let mut normal = g.clone();
    cast(&mut normal, spell, Some(target));
    resolve(&mut normal);
    assert_eq!(normal.state.players[Q.index()].life, 20);
    assert_eq!(normal.state.players[P.index()].cards_discarded_this_turn, 0);
    g.state.players[P.index()].mana = [0; 6];
    let island = put(&mut g, P, "Snow-Covered Island", Zone::Hand);
    let mut short = g.clone();
    for id in [payment, reserve] {
        short.move_object(id, Zone::Library);
    }
    reject(&mut short, alternative.clone());
    apply_raw_and_index(&mut g, alternative);
    choose_targets(&mut g, &[target]);
    pay_flashback(&mut g, &[payment, island]);
    for id in [island, payment] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(reserve).zone, Zone::Hand);
    assert_eq!(g.state.players[P.index()].cards_discarded_this_turn, 2);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    resolve(&mut g);
    assert_eq!(g.state.players[Q.index()].life, 20);
    assert_eq!(g.object_view(threat).zone, Zone::Graveyard);
}
