use crate::{forks::branch, support::*};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

use crate::forks::aim;
use rustmage::PaidCastOrigin;

const BATTLES: ManaCost = ManaCost::with_symbols(2, &[ChoiceColor::White; 2]);
const GHOSTBLADE: ManaCost = ManaCost::with_symbols(5, &[ChoiceColor::White]);
const FLITTERSTEP: ManaCost = ManaCost::with_symbols(5, &[ChoiceColor::Blue]);

fn bestow(g: &mut Game, card: CardId, host: CardId, cost: ManaCost, reduction: u32) {
    let mv = g.object_view(card).card.fixed_mana_value();
    let announce = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Bestow,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    let mut mana = cost.colored;
    mana[5] = cost.generic - reduction;
    let last = mana.iter().rposition(|n| *n > 0).unwrap();
    g.state.players[0].mana = mana;
    g.state.players[0].mana[last] -= 1;
    reject(g, announce.clone());
    g.state.players[0].mana = mana;
    branch(g, announce);
    aim(g, Target::Card(host));
    pay(g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.observe(P).stack[0].mana_value(), mv);
    assert_eq!(g.object_view(card).kinds, ENCHANTMENT_KIND);
    assert!(g.object_view(card).has_subtype("Aura"));
}

#[test]
fn eidolons_cast_normally_or_as_auras_and_survive_illegal_and_lost_hosts() {
    for (name, cost) in [
        ("Flitterstep Eidolon", FLITTERSTEP),
        ("Ghostblade Eidolon", GHOSTBLADE),
        ("Eidolon of Countless Battles", BATTLES),
    ] {
        let mut g = scenario(P);
        let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        let check = |game: &Game| {
            let t = game.object_view(card);
            assert_eq!(t.zone, Zone::Battlefield);
            assert!(t.has_subtype("Spirit") && !t.has_subtype("Aura"));
            assert_eq!(t.kinds, CREATURE_KIND | ENCHANTMENT_KIND);
            assert!(t.attached_to.is_none() && !t.tapped);
            assert_eq!(stats(game, card), (1, 1));
        };
        let mut normal = g.clone();
        cast(&mut normal, card, None);
        assert_eq!(
            normal.object_view(card).kinds,
            ENCHANTMENT_KIND | CREATURE_KIND
        );
        settle(&mut normal);
        check(&normal);
        bestow(&mut g, card, host, cost, 0);
        let mut blink = g.clone();
        blink.move_object(host, Zone::Exile);
        blink.move_object(host, Zone::Battlefield);
        settle(&mut blink);
        check(&blink);
        assert_eq!(stats(&blink, host), (2, 2));
        settle(&mut g);
        assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
        assert_eq!(stats(&g, host), (3, 3));
        let aura = g.object_ref(card);
        g.state.objects[host as usize].tapped = true;
        g.move_object(host, Zone::Graveyard);
        g.state_based_actions();
        assert_eq!(g.object_ref(card), aura);
        check(&g);
    }
}

#[test]
fn battles_counts_its_controllers_creatures_and_auras_once_in_either_form() {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let own = put(&mut g, P, "Eidolon of Countless Battles", Zone::Battlefield);
    put(&mut g, P, "Leyline of Anticipation", Zone::Battlefield);
    let aura = put(&mut g, P, "Flight", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(ally)));
    settle(&mut g);
    assert_eq!(stats(&g, own), (3, 3));
    let card = put(&mut g, P, "Eidolon of Countless Battles", Zone::Hand);
    assert_eq!(
        (g.object_view(card).power, g.object_view(card).toughness),
        (0, 0)
    );
    bestow(&mut g, card, host, BATTLES, 0);
    settle(&mut g);
    assert_eq!(stats(&g, host), (6, 6));
    assert_eq!(stats(&g, own), (4, 4));
    g.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&g, host), (5, 5));
    g.move_object(host, Zone::Graveyard);
    g.state_based_actions();
    assert_eq!(stats(&g, own), (3, 3));
    assert_eq!(stats(&g, card), (3, 3));
}

#[test]
fn ghostblade_hits_twice_and_flitterstep_evades_blocks_before_and_after_detachment() {
    for (name, cost) in [
        ("Flitterstep Eidolon", FLITTERSTEP),
        ("Ghostblade Eidolon", GHOSTBLADE),
    ] {
        let mut g = scenario(P);
        let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = put(&mut g, P, name, Zone::Hand);
        bestow(&mut g, card, host, cost, 0);
        settle(&mut g);
        for active in [Q, P] {
            g.state.step = Step::End;
            g.give_priority();
            passes(&mut g);
            assert_eq!(g.state.active, active);
        }
        for detached in [false, true] {
            let mut combat = g.clone();
            let (attacker, power) = if detached {
                combat.move_object(host, Zone::Exile);
                combat.state_based_actions();
                (card, 1)
            } else {
                (host, 3)
            };
            combat.state.step = Step::Attackers;
            combat.state.pending = Pending::Attackers;
            act(&mut combat, Action::Attack { card: attacker });
            act(&mut combat, Action::FinishAttackers);
            passes(&mut combat);
            if !detached {
                assert!(!combat.object_view(card).tapped);
            }
            if cost == FLITTERSTEP {
                reject(&mut combat, Action::Block { blocker, attacker });
                act(&mut combat, Action::FinishBlockers);
                passes(&mut combat);
                assert_eq!(combat.state.players[1].life, 20 - power);
            } else {
                act(&mut combat, Action::FinishBlockers);
                passes(&mut combat);
                assert_eq!(combat.state.step, Step::FirstStrikeDamage);
                assert_eq!(combat.state.players[1].life, 20 - power);
                passes(&mut combat);
                assert_eq!(combat.state.players[1].life, 20 - 2 * power);
            }
        }
    }
}

#[test]
fn hero_stacks_generic_reductions_for_bestow_but_not_creature_casts() {
    let mut g = scenario(P);
    let hero = put(&mut g, P, "Hero of Iroas", Zone::Battlefield);
    let other = put(&mut g, P, "Hero of Iroas", Zone::Battlefield);
    let card = put(&mut g, P, "Eidolon of Countless Battles", Zone::Hand);
    let mut creature = g.clone();
    creature.state.players[0].mana = [2, 0, 0, 0, 0, 0];
    reject(&mut creature, Action::AnnounceCast { card });
    creature.state.players[0].mana[5] = 1;
    cast(&mut creature, card, None);
    assert_eq!(creature.state.players[0].mana, [0; 6]);
    settle(&mut creature);
    assert_eq!(stats(&creature, hero), (2, 2));
    bestow(&mut g, card, hero, BATTLES, 2);
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, hero), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, hero), (6, 6));
    assert_eq!(stats(&g, other), (2, 2));
    let flight = put(&mut g, P, "Flight", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: flight });
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, flight, Some(Target::Card(other)));
    settle(&mut g);
    assert_eq!(g.counter_count(other, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[0].mana, [0; 6]);
}
