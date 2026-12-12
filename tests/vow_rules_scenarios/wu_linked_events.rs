use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CIRCLE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::SubtypeNamedByTemporaryExile("Vampire"),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn cast_must_share_a_name_with_a_still_exiled_card_of_the_same_source_incarnation() {
    let definition = Card::from_name("Short Bow").unwrap();
    let bat = Card::from_name("Vampire Nighthawk").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &CIRCLE)]);
    let p = Player::P0;
    for (exiled, cast_def, expected) in [
        (bat, bat, 2),
        (bat, Card::from_name("Vampire Interloper").unwrap(), 0),
        (Card::GoblinPiker, Card::GoblinPiker, 0),
    ] {
        let mut g = scenario(p);
        let first = spawn(&mut g, p.other(), definition, Zone::Battlefield);
        let second = spawn(&mut g, p.other(), definition, Zone::Battlefield);
        let held = spawn(&mut g, p, exiled, Zone::Battlefield);
        g.exile_objects_until_source_leaves(g.object_ref(first), &[g.object_ref(held)]);
        assert_eq!(g.object_view(held).zone, Zone::Exile);
        let mut stale = g.clone();
        stale.move_object(held, Zone::Graveyard);
        stale.move_object(held, Zone::Exile);
        let s = spawn(&mut stale, p, cast_def, Zone::Hand);
        cast(&mut stale, s, None);
        settle(&mut stale);
        assert_eq!(stale.state.players[p.other().index()].life, 20);
        let s = spawn(&mut g, p, cast_def, Zone::Hand);
        cast(&mut g, s, None);
        assert!(
            g.state
                .stack
                .iter()
                .filter(|packet| packet.kind != StackKind::Spell)
                .all(|packet| packet.source.unwrap().id != second)
        );
        g.move_object(first, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 20 + expected);
    }
}
const MIMIC: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Attached,
            amount: 1,
            exceptions: CopyExceptions {
                add_spirit_subtype: true,
                ..CopyExceptions::NONE
            },
        }],
    }],
    ..CardRules::EMPTY
};
#[test]
fn enchanted_copy_uses_the_current_or_last_aura_attachment_and_its_copiable_characteristics() {
    let aura = Card::from_name("Blanchwood Armor").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &MIMIC)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let bearer = spawn(&mut root, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let source = spawn(&mut root, p, aura, Zone::Hand);
    cast(&mut root, source, Some(Target::Card(bearer)));
    settle(&mut root);
    let view = root.object_view(source);
    assert!(root.queue_trigger(&view, 0));
    root.prepare_triggers();
    for simultaneous in [false, true] {
        let mut g = root.clone();
        g.apply_temporary_copy(
            g.object_ref(bearer),
            CopyRecipe::new(Card::GoblinPiker),
            CopyDeadline::EndOfTurn,
        );
        g.add_counter(bearer, CounterKind::PlusOne, 2);
        if simultaneous {
            let events = g.move_objects_raw(&[bearer, source], Zone::Graveyard);
            g.finish_zone_events(&events, &[]);
        } else {
            g.move_object(source, Zone::Hand);
        }
        settle(&mut g);
        let copy = g
            .state
            .objects
            .iter()
            .position(|o| o.is_token() && o.zone == Zone::Battlefield)
            .unwrap() as CardId;
        assert_eq!(g.object_view(copy).name, "Goblin Piker");
        assert_eq!(stats(&g, copy), (2, 1));
        assert!(g.has_subtype(copy, "Spirit"));
    }
    let mut stale = root;
    stale.move_object(bearer, Zone::Hand);
    stale.move_object(bearer, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.state.objects.iter().all(|o| !o.is_token()));
}
