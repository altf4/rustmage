//! Per-blocker identity, exact delayed triggers, and private face-down entries.
use crate::flows::{advance, apply_raw_and_index, attack, resolve, start_step};
use crate::keywords::{pass_pair, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

fn block(g: &mut Game, attacker: CardId, blockers: &[CardId]) {
    attack(g, attacker);
    advance(g, |g| g.state.pending == Pending::Blockers);
    for &blocker in blockers {
        act(g, Action::Block { attacker, blocker });
    }
    act(g, Action::FinishBlockers);
}

#[test]
fn becoming_blocked_damages_only_the_prescribed_combatants() {
    for (name, amount) in [("Battle-Scarred Goblin", 1), ("Goblin Swine-Rider", 2)] {
        let mut g = scenario(P);
        let a = put(&mut g, P, name, Zone::Battlefield);
        let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let reserve = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let first = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in [a, ally] {
            act(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        for blocker in [first, second] {
            act(
                &mut g,
                Action::Block {
                    attacker: a,
                    blocker,
                },
            );
        }
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.stack.len(), 1);
        resolve(&mut g);
        assert_eq!(g.object_view(first).damage, amount);
        assert_eq!(g.object_view(second).damage, amount);
        assert_eq!(g.object_view(reserve).damage, 0);
        assert_eq!(g.object_view(ally).damage, if amount == 2 { 2 } else { 0 });
        assert_eq!(g.on_battlefield(a), amount == 1);
    }
}

#[test]
fn artifact_blockers_trigger_individually() {
    for name in ["Ogre Leadfoot", "Tel-Jilad Wolf"] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let first = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        let second = put(&mut g, Q, "Gingerbrute", Zone::Battlefield);
        let other = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        block(&mut g, attacker, &[first, second, other]);
        resolve(&mut g);
        assert!(g.on_battlefield(other));
        if name == "Ogre Leadfoot" {
            for id in [first, second] {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
        } else {
            assert_eq!(stats(&g, attacker), (8, 8));
            for id in [first, second] {
                assert!(g.on_battlefield(id));
            }
        }
    }
}

#[test]
fn end_of_combat_effects_resolve_even_if_the_source_died() {
    for name in ["Tangle Asp", "Venomous Dragonfly", "Sawtooth Ogre"] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
        if name == "Venomous Dragonfly" {
            assert!(g.keywords(attacker).contains(Keywords::FLYING));
        }
        block(&mut g, attacker, &[blocker]);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.object_view(attacker).zone, Zone::Graveyard, "{name}");
        assert!(g.on_battlefield(blocker));
        let mut blink = g.clone();
        blink.move_object(blocker, Zone::Hand);
        blink.move_object(blocker, Zone::Battlefield);
        advance(&mut blink, |g| g.state.step == Step::EndCombat);
        resolve(&mut blink);
        assert!(blink.on_battlefield(blocker));
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        assert_eq!(g.state.stack.len(), 1, "{name}");
        resolve(&mut g);
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard, "{name}");
    }
}

#[test]
fn recluse_has_madness_and_spares_black_creatures() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Seize the Spoils", Zone::Hand);
    let id = put(&mut g, P, "Gorgon Recluse", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    let object = g.object_ref(id);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    let payment = [0, 0, 2, 0, 0, 0];
    g.state.players[P.index()].mana = payment;
    pass_pair(&mut g);
    let object = g.object_ref(id);
    act(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(&mut g, Action::PayCosts { payment });
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Madness
    );
    settle(&mut g);
    assert!(g.on_battlefield(id));
    for (name, dies) in [("Hill Giant", true), ("Gorgon Recluse", false)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let blocker = put(&mut g, Q, "Gorgon Recluse", Zone::Battlefield);
        block(&mut g, attacker, &[blocker]);
        assert_eq!(g.state.stack.len(), usize::from(dies));
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        assert!(g.on_battlefield(attacker));
        resolve(&mut g);
        assert_eq!(g.on_battlefield(attacker), !dies);
    }
}

#[test]
fn basilisk_needs_actual_damage_and_tracks_the_exact_recipient() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Lowland Basilisk", Zone::Battlefield);
    let creature = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    block(&mut g, source, &[creature]);
    assert!(g.state.stack.is_empty());
    let mut no_damage = g.clone();
    no_damage.set_counters(creature, Counters::of(CounterKind::Shield, 1));
    advance(&mut no_damage, |g| g.state.step == Step::EndCombat);
    resolve(&mut no_damage);
    assert!(no_damage.on_battlefield(creature));
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(creature).damage, 1);
    advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert!(g.on_battlefield(creature));
    resolve(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn east_mark_triggers_once_per_damaged_goblin_or_orc() {
    for (name, dies) in [("Masked Vandal", true), ("Hill Giant", false)] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "East-Mark Cavalier", Zone::Battlefield);
        let creature = put(&mut g, Q, name, Zone::Battlefield);
        block(&mut g, source, &[creature]);
        assert!(!g.object_view(source).tapped);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.state.stack.len(), usize::from(dies));
        assert_eq!(g.object_view(creature).damage, 2);
        resolve(&mut g);
        assert_eq!(g.on_battlefield(creature), !dies);
    }
}

#[test]
fn treefolk_destroys_each_aura_on_the_opposing_creature() {
    let mut g = scenario(P);
    let bearer = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let mystic = put(&mut g, Q, "Treefolk Mystic", Zone::Battlefield);
    let mut enchant = |id| {
        let card = put(&mut g, P, "Knight's Pledge", Zone::Hand);
        cast(&mut g, card, Some(Target::Card(id)));
        resolve(&mut g);
        card
    };
    let a = enchant(bearer);
    let b = enchant(bearer);
    let own = enchant(mystic);
    block(&mut g, bearer, &[mystic]);
    resolve(&mut g);
    for id in [a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(own));
    assert_eq!(stats(&g, bearer), (2, 2));
}

#[test]
fn phyrexians_restrict_destruction_by_color_and_bypass_regeneration() {
    const PROTECT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[Instruction::Regenerate(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &PROTECT)]);
    for (name, matching) in [
        ("Phyrexian Reaper", "Bear Cub"),
        ("Phyrexian Slayer", "Serra Angel"),
        ("Phyrexian Bloodstock", "Serra Angel"),
    ] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Zone::Battlefield);
        let target = put(&mut g, Q, matching, Zone::Battlefield);
        let other = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        let spell = put(&mut g, P, "Opt", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        resolve(&mut g);
        assert_eq!(g.observe(P).regeneration_shields.len(), 1);
        if name == "Phyrexian Bloodstock" {
            g.move_object(attacker, Zone::Hand);
            g.prepare_triggers();
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(other),
                },
            );
            triggered(&mut g, &[Target::Card(target)]);
        } else {
            if name == "Phyrexian Slayer" {
                assert!(g.keywords(attacker).contains(Keywords::FLYING));
            }
            block(&mut g, attacker, &[target, other]);
            assert_eq!(g.state.stack.len(), 1);
            resolve(&mut g);
        }
        assert!(g.on_battlefield(other));
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
    }
}

#[test]
fn inspector_can_decline_or_privately_inspect_the_defending_hand() {
    let mut g = scenario(P);
    let inspector = put(&mut g, P, "Port Inspector", Zone::Battlefield);
    let first = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let secret = put(&mut g, Q, "Forest", Zone::Hand);
    block(&mut g, inspector, &[first, second]);
    pass_pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(decline.observe(P).hand_choice.is_none());
    apply_raw_and_index(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(Q).hand_choice.is_none());
    assert_eq!(
        g.observe(P).hand_choice.unwrap().inspected_cards.unwrap()[0].id,
        secret
    );
    apply_raw_and_index(&mut g, Action::ChooseHandCard { object: None });
    assert_eq!(g.object_view(secret).zone, Zone::Hand);
}

#[test]
fn mach_one_has_a_single_trigger_allowance_per_turn() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Hill Giant", Zone::Library);
    let source = play(&mut g, "MACH-1, Swooping Scoundrel");
    pass_pair(&mut g);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: first,
            destination: LibraryDestination::Graveyard,
        },
    );
    resolve(&mut g);
    g.gain_life(P, 1);
    assert!(g.state.pending_triggers.is_empty());
    start_step(&mut g, Step::End);
    pass_pair(&mut g);
    let second = put(&mut g, P, "Hill Giant", Zone::Library);
    g.gain_life(P, 1);
    g.gain_life(P, 1);
    assert_eq!(g.state.pending_triggers.len(), 1);
    g.prepare_triggers();
    pass_pair(&mut g);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: second,
            destination: LibraryDestination::Graveyard,
        },
    );
    resolve(&mut g);
    for id in [first, second] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn manifest_uses_one_private_entry_per_card_without_manifest_dread() {
    for (name, count) in [
        ("Sultai Emissary", 1),
        ("Soul Summons", 1),
        ("Ethereal Ambush", 2),
    ] {
        let mut g = scenario(P);
        let next = put(&mut g, P, "Island", Zone::Library);
        let top = put(&mut g, P, "Hill Giant", Zone::Library);
        let card = play(&mut g, name);
        resolve(&mut g);
        if name == "Sultai Emissary" {
            assert!(g.observe(P).face_down_permanents.is_empty());
            g.move_object(card, Zone::Graveyard);
            resolve(&mut g);
        }
        let public = g.observe(Q);
        assert!(public.last_manifest_dread.is_none());
        assert_eq!(public.face_down_permanents.len(), count);
        assert!(
            public
                .face_down_permanents
                .iter()
                .all(|row| row.underlying.is_none() && row.cause == FaceDownCause::Manifest)
        );
        assert_eq!(g.state.players[P.index()].library.len(), 10 - count);
        assert_eq!(stats(&g, top), (2, 2));
        assert_eq!(g.on_battlefield(next), count == 2);
        assert!(
            !g.legal_actions()
                .iter()
                .any(|a| matches!(a,Action::BeginFaceUp{object,..} if object.card==next))
        );
        choose(
            &mut g,
            |a| matches!(a,Action::BeginFaceUp{object,..} if object.card==top),
        );
        choose(&mut g, |a| matches!(a, Action::PayFaceUp { .. }));
        resolve(&mut g);
        assert_eq!(g.object_view(top).name, "Hill Giant");
        assert_eq!(stats(&g, top), (3, 3));
    }
}
