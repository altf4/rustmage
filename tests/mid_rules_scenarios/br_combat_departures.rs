use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};
const WOLF: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBecomesBlocked,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowCreaturesBlockingSource {
                power: -1,
                toughness: -1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureBlockingSourceDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(PlayerSet::EventPlayer, 1)],
        },
    ],
    ..CardRules::EMPTY
};
const CURSE: CardRules = CardRules {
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
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(0)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::CreatureDies {
                relation: CastRelation::Any,
                other: true,
                nontoken: false,
                subtype: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AttachedCreatureDies,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: false,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::DeathEventPower),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
        },
    ],
    ..CardRules::EMPTY
};
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn current_blockers_are_pumped_while_the_creature_death_trigger_keeps_its_predeath_relation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WOLF)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let a = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    for blocker in [a, b] {
        act(
            &mut g,
            Action::Block {
                blocker,
                attacker: source,
            },
        );
    }
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.stack.len(), 1);
    let mut both = g.clone();
    settle(&mut both);
    assert_eq!((stats(&both, a), stats(&both, b)), ((1, 1), (1, 1)));
    g.move_object(b, Zone::Exile);
    g.move_object(b, Zone::Battlefield);
    settle(&mut g);
    assert_eq!((stats(&g, a), stats(&g, b)), ((1, 1), (2, 2)));
    g.move_object(b, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let old = g.death_trigger_sources();
    let events = g.move_objects_raw(&[source, a], Zone::Graveyard);
    g.finish_zone_events(&events, &old);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 19);
}
#[test]
fn enchanted_creatures_own_their_death_grants_and_aura_controller_uses_bearer_lki_privately() {
    let aura = Card::from_name("Witness Protection").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &CURSE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let target = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let aura_id = spawn(&mut g, p, aura, Zone::Hand);
    cast(&mut g, aura_id, Some(Target::Card(host)));
    settle(&mut g);
    let mut simultaneous = g.clone();
    g.move_object(target, Zone::Graveyard);
    g.prepare_triggers();
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(
        (trigger.controller, trigger.source.unwrap().object),
        (p.other(), g.object_ref(host))
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 21);
    let prev = simultaneous.death_trigger_sources();
    let batch = simultaneous.move_objects_raw(&[aura_id, target], Zone::Graveyard);
    simultaneous.finish_zone_events(&batch, &prev);
    simultaneous.prepare_triggers();
    settle(&mut simultaneous);
    assert_eq!(simultaneous.state.players[p.other().index()].life, 21);
    g.move_object(host, Zone::Graveyard);
    g.give_priority();
    g.prepare_triggers();
    pair(&mut g);
    let offered: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter_map(|a| {
            if let Action::SelectLibrary { card } = a {
                Some(card)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(offered.len(), 3);
    assert_eq!(g.observe(p).library_selection.unwrap().candidates.len(), 3);
    assert!(
        g.observe(p.other())
            .library_selection
            .is_none_or(|v| v.remaining.is_empty() && v.candidates.is_empty())
    );
    let choice = offered[1];
    act(&mut g, Action::SelectLibrary { card: choice });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(choice).zone, Zone::Hand);
    assert_eq!(g.state.players[p.other().index()].life, 21);
}
