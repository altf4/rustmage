use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn put_waiting_triggers(g: &mut Game) {
    for _ in 0..12 {
        if g.state.pending == Pending::Priority
            && g.state.pending_triggers.is_empty()
            && g.state.ordering_triggers.is_empty()
        {
            return;
        }
        choose(g, |a| {
            matches!(a, Action::PutTrigger { .. } | Action::FinishTargets)
        });
    }
    panic!("expected waiting triggers to fit on the stack");
}

const BLUE_COPY_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ManaSpentForSpell,
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCastSpell {
            prior_spells: false,
        }],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 3, 0, 0, 0, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::Unrestricted,
                spell_bonus: ManaSpellBonus::CopyInstantSorcery,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn copy_mana_triggers_for_each_unit_spent_on_a_sorcery_even_after_its_source_leaves() {
    let _scope = fixture_rules::activate(&[(card("Pyromancer's Goggles"), &BLUE_COPY_MANA)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Pyromancer's Goggles", Zone::Battlefield);
        let old = game.object_ref(source);
        game.clear_step_mana(false, false);
        choose(
            &mut game,
            |a| matches!(a, Action::AnnounceMana { card, .. } if *card == source),
        );
        pay(&mut game);
        game.move_object(source, Zone::Graveyard);

        let mut creature_game = game.clone();
        let drake = put(&mut creature_game, player, "Wind Drake", Zone::Hand);
        cast(&mut creature_game, drake, None);
        put_waiting_triggers(&mut creature_game);
        assert_eq!(creature_game.state.stack.len(), 1);
        assert_eq!(
            creature_game.observe(player).inert_mana_copy_sources,
            vec![old]
        );
        settle(&mut creature_game);
        assert!(creature_game.on_battlefield(drake));

        let divination = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, divination, None);
        let original = game.state.stack[0].id;
        put_waiting_triggers(&mut game);
        assert_eq!(
            game.state
                .stack
                .iter()
                .filter(|item| {
                    item.copy_event.is_some()
                        && item.source.is_some_and(|source| source.object == old)
                })
                .count(),
            3,
        );
        assert!(game.mana_lot_views().is_empty());
        assert!(game.observe(player).inert_mana_copy_sources.is_empty());
        assert!(game.counter_stack_item(original, false));
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 6);
    }
}

const CHOSEN_TYPE_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureType),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn chosen_type_creature_spell_filter_excludes_kindred_instants() {
    const NARROW: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::SourceChosenCreatureSpell,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CHOSEN_TYPE_OBSERVER
    };
    const BROAD: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::SourceChosenCreatureType,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        }],
        ..CHOSEN_TYPE_OBSERVER
    };
    let _scope = fixture_rules::activate(&[
        (card("Arcane Signet"), &NARROW),
        (card("Mind Stone"), &BROAD),
    ]);
    for player in [Player::P0, Player::P1] {
        for (name, kindred, matches) in [
            ("Bear Cub", false, true),
            ("Nameless Inversion", true, true),
            ("Wind Drake", false, false),
        ] {
            let mut game = scenario(player);
            for observer in ["Arcane Signet", "Mind Stone"] {
                let source = put(&mut game, player, observer, Zone::Battlefield);
                game.set_entry_value(
                    game.object_ref(source),
                    EntryChoiceValue::CreatureType(CreatureType::printed("Bear")),
                );
            }
            let target = kindred.then(|| {
                Target::Card(put(
                    &mut game,
                    player.other(),
                    "Bear Cub",
                    Zone::Battlefield,
                ))
            });
            let spell = put(&mut game, player, name, Zone::Hand);
            let opening_life = game.state.players[player.index()].life;
            cast(&mut game, spell, target);
            put_waiting_triggers(&mut game);
            settle(&mut game);
            assert_eq!(
                game.state.players[player.index()].life,
                opening_life + i128::from(matches),
                "{name}"
            );
            assert_eq!(
                game.state.players[player.index()].cards_drawn_this_turn,
                u64::from(matches && !kindred),
                "{name}"
            );
        }
    }
}
