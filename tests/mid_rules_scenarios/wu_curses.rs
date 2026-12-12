use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{CardName, cards::*, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    extras: &CardExtras {
        enchant_player: true,
        entry_choice: Some(EntryChoiceKind::CardName),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EnchantedPlayerNamedSpellTax(2)],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::EnchantedPlayerCastsChosenName,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::EnchantedPlayerTurn,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::Upkeep,
                    relation: CastRelation::Any,
                    guard: StepGuard::Always,
                },
            },
            targets: TargetPlan::Single(TargetSpec {
                min: 0,
                max: usize::MAX,
                rule: TargetRule::Filtered {
                    base: &TargetRule::Player {
                        opponent_only: false,
                    },
                    predicate: &TargetPredicate::OtherThanEventPlayer,
                },
            }),
            program: &[Instruction::DrawScaled(
                PlayerSet::Targeted,
                AmountValue::EventPlayerStat(StatValue::AttachedToPlayerWithSubtype("Curse")),
            )],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn named_spell_tax_and_observer_follow_the_enchanted_player_even_when_self_enchanted() {
    let curse = Card::from_name("Curse of Hospitality").unwrap();
    let _rules = fixture_rules::activate(&[(curse, &AURA)]);
    let p = Player::P0;
    for controller in [p, p.other()] {
        let mut g = scenario(p);
        let id = spawn(&mut g, controller, curse, Zone::Battlefield);
        g.state.objects[id as usize].attached_to_player = Some(p);
        g.set_entry_value(
            g.object_ref(id),
            EntryChoiceValue::CardName(CardName::from_name("Opt").unwrap()),
        );
        let opt = put(&mut g, p, "Opt", Zone::Hand);
        let other = put(&mut g, p.other(), "Opt", Zone::Hand);
        let b = put(&mut g, p, "Bear Cub", Zone::Hand);
        assert_eq!(g.spell_generic_tax(p, opt, g.object_view(opt).card), 2);
        assert_eq!(
            g.spell_generic_tax(p.other(), other, g.object_view(other).card),
            0
        );
        assert_eq!(g.spell_generic_tax(p, b, g.object_view(b).card), 0);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        reject(&mut g, Action::AnnounceCast { card: opt });
        g.state.players[p.index()].mana[5] = 2;
        cast(&mut g, opt, None);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert!(
            g.state.stack.iter().any(
                |s| s.source.is_some_and(|source| source.id == id) && s.event_player == Some(p)
            ) || g
                .state
                .pending_triggers
                .iter()
                .any(|s| s.event_player == Some(p))
        );
    }
}

#[test]
fn enchanted_upkeep_remembers_the_player_and_counts_other_controllers_curses_at_resolution() {
    let curse = Card::from_name("Curse of Hospitality").unwrap();
    let _rules = fixture_rules::activate(&[(curse, &AURA)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let first = spawn(&mut g, p.other(), curse, Zone::Battlefield);
    g.state.objects[first as usize].attached_to_player = Some(p);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    let second = spawn(&mut g, p, curse, Zone::Battlefield);
    g.state.objects[second as usize].attached_to_player = Some(p);
    g.state.objects[first as usize].attached_to_player = Some(p.other());
    put(&mut g, p.other(), "Forest", Zone::Library);
    let draws = g.state.players[p.other().index()].cards_drawn_this_turn;
    settle(&mut g);
    assert_eq!(
        g.state.players[p.other().index()].cards_drawn_this_turn,
        draws + 1
    );
}
