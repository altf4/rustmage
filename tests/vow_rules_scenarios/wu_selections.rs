use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const COPY_ZOMBIES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::NontokenSubtype("Zombie")),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyToken {
            subject: Subject::Entering,
            amount: 1,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn nontoken_subtype_includes_a_matching_source_and_never_recurses_on_its_token() {
    let zombie = Card::from_name("Diregraf Ghoul").unwrap();
    let _rules = fixture_rules::activate(&[(zombie, &COPY_ZOMBIES)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, zombie, Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    let count = |g: &Game| {
        g.state
            .objects
            .iter()
            .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
            .count()
    };
    assert_eq!(count(&g), 1);
    for (owner, card) in [(p, Card::GrizzlyBears), (p.other(), zombie)] {
        let creature = spawn(&mut g, owner, card, Zone::Hand);
        g.move_object(creature, Zone::Battlefield);
        // The opposing Zombie sees itself enter. The original watcher is silent.
        assert!(
            g.state
                .pending_triggers
                .iter()
                .all(|packet| packet.controller != p)
        );
    }
}

const ARRIVALS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardEntersYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardsEnterYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn graveyard_batch_counts_creature_cards_individually_and_keeps_grouped_event() {
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &ARRIVALS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    spawn(&mut g, p, observer, Zone::Battlefield);
    let first = spawn(&mut g, p, Card::GrizzlyBears, Zone::Library);
    let second = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
    let rival = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let land = spawn(&mut g, p, Card::Forest, Zone::Hand);
    let token =
        g.create_token_batch_capture(p, Card::from_catalogue_id(5290), 1, false, None, true)[0];
    let events = g.move_objects_raw(&[first, second, rival, land, token.card], Zone::Graveyard);
    g.finish_zone_events(&events, &[]);
    let packets = &g.state.pending_triggers;
    let mut each: Vec<_> = packets
        .iter()
        .filter(|packet| packet.kind == StackKind::TriggeredAbility { ability: 0 })
        .map(|packet| packet.event_object.as_ref().unwrap().object.card)
        .collect();
    each.sort_unstable();
    assert_eq!(each, [first, second]);
    assert_eq!(
        packets
            .iter()
            .filter(|packet| packet.kind == StackKind::TriggeredAbility { ability: 1 })
            .count(),
        1
    );
}

const LIBRARY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutGraveyardSourceSecondFromTop],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
#[test]
fn exact_graveyard_source_goes_second_from_top_and_preserves_private_knowledge() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LIBRARY)]);
    let p = Player::P0;
    for count in 0..=2 {
        let mut g = scenario(p);
        while g.state.players[p.index()].library.len() > count {
            let card = g.top_library_card(p).unwrap();
            g.move_object(card, Zone::Hand);
        }
        let top = g.top_library_card(p).map(|card| g.object_ref(card));
        if let Some(top) = top {
            g.remember_private_library_top(p, p, top);
        }
        let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Graveyard);
        let activation = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        act(&mut g, activation);
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(source, Zone::Hand);
        stale.move_object(source, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
        settle(&mut g);
        let library = &g.state.players[p.index()].library;
        assert_eq!(library.iter().rev().nth(count.min(1)), Some(&source));
        if top.is_some() {
            assert_eq!(g.private_library_top(p, p), top);
            assert_eq!(g.private_library_top(p.other(), p), None);
            assert_eq!(g.public_library_top(p), None);
        } else {
            assert_eq!(g.public_library_top(p), Some(g.object_ref(source)));
        }
    }
}

const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellNotCastFromHand),
        &[Instruction::Counter],
    ),
    ..CardRules::EMPTY
};
#[test]
fn counter_restriction_reads_original_cast_origin_but_allows_an_uncast_copy() {
    let negate = Card::from_name("Negate").unwrap();
    let _rules = fixture_rules::activate(&[(negate, &COUNTER)]);
    let p = Player::P1;
    for from_grave in [false, true] {
        let mut g = scenario(p);
        let spell = spawn(
            &mut g,
            p,
            Card::Divination,
            if from_grave {
                Zone::Graveyard
            } else {
                Zone::Hand
            },
        );
        let counter = spawn(&mut g, p.other(), negate, Zone::Hand);
        if from_grave {
            g.grant_graveyard_permission(p, g.object_ref(spell), GraveyardCastKind::FlashbackZero);
            act(
                &mut g,
                Action::AnnounceGrantedZeroFlashback {
                    card: spell,
                    flash_surcharge: false,
                },
            );
            pay(&mut g);
        } else {
            cast(&mut g, spell, None);
        }
        if g.actor() != Some(p.other()) {
            act(&mut g, Action::Pass);
        }
        if from_grave {
            cast(&mut g, counter, Some(Target::Spell(spell)));
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Exile);
        } else {
            reject(&mut g, Action::AnnounceCast { card: counter });
            let original = g.state.stack.last().unwrap().clone();
            let copy = g.allocate_spell_copy(&original, p);
            let id = copy.source.unwrap().id;
            g.state.stack.push(copy);
            act(&mut g, Action::AnnounceCast { card: counter });
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Spell(spell),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Spell(id),
                },
            );
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        }
    }
}
