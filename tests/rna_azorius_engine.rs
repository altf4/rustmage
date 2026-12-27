//! Shared resolution and turn rules needed by the Azorius set scenarios.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const MAIN_PHASE_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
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
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastDuringOwnMainPhase,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
const INSTANT_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CasterMainPhase {
                filter: &CastFilter::Instant,
            },
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const COPY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn addendum_aura_uses_exact_cast_history_at_entry_and_trigger_resolution() {
    let aura_card = named("Stasis Field");
    let _rules = fixture_rules::activate(&[(aura_card, &MAIN_PHASE_AURA)]);
    for player in [Player::P0, Player::P1] {
        for (active, cast_step, entry_step, qualifies) in [
            (player, Step::Main1, Step::End, true),
            (player, Step::Main2, Step::End, true),
            (player, Step::Upkeep, Step::Main1, false),
            (player.other(), Step::Main1, Step::Main2, false),
        ] {
            let mut game = scenario(active);
            let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            let aura = spawn(&mut game, player, aura_card, Zone::Hand);
            game.state.step = cast_step;
            if active == player {
                let shock = put(&mut game, player, "Shock", Zone::Hand);
                cast(&mut game, shock, Some(Target::Player(player.other())));
            } else {
                act(&mut game, Action::Pass);
            }
            cast(&mut game, aura, Some(Target::Card(creature)));
            game.state.step = entry_step;
            pass_pair(&mut game);
            assert_eq!(game.object_view(aura).zone, Zone::Battlefield);
            assert_eq!(
                game.state
                    .stack
                    .iter()
                    .any(|row| matches!(row.kind, StackKind::TriggeredAbility { .. })),
                qualifies
            );
            settle(&mut game);
            assert_eq!(
                game.keywords(creature).contains(Keywords::LIFELINK),
                qualifies
            );

            game.move_object(aura, Zone::Exile);
            game.state.step = Step::Main1;
            let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
            let mut entry = game.entry_move(aura, Zone::Battlefield, false);
            entry.attachment = Some(game.object_ref(second));
            game.stage_entries(vec![entry], None);
            game.advance_entries();
            game.prepare_triggers();
            assert!(game.state.stack.is_empty());
            assert!(!game.keywords(second).contains(Keywords::LIFELINK));
        }
    }
}

#[test]
fn addendum_aura_copy_enters_without_inheriting_the_original_cast() {
    let aura_card = named("Stasis Field");
    let copier_card = named("Giant Growth");
    let _rules =
        fixture_rules::activate(&[(aura_card, &MAIN_PHASE_AURA), (copier_card, &COPY_SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let aura = spawn(&mut game, player, aura_card, Zone::Hand);
    let copier = spawn(&mut game, player, copier_card, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    cast(&mut game, copier, Some(Target::Spell(aura)));
    pass_pair(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let copy = copy.source.unwrap().id;
    pass_pair(&mut game);
    assert_eq!(game.object_view(copy).zone, Zone::Battlefield);
    assert_eq!(game.state.stack.len(), 1);
    assert!(!game.keywords(creature).contains(Keywords::LIFELINK));
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::LIFELINK));
}

#[test]
fn main_phase_cast_observer_matches_its_controllers_instants_with_a_nonempty_stack() {
    let provider = named("Phyrexian Arena");
    let _rules = fixture_rules::activate(&[(provider, &INSTANT_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, provider, Zone::Battlefield);
        let sorcery = put(&mut game, player, "Divination", Zone::Hand);
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        let opposing = put(&mut game, player.other(), "Shock", Zone::Hand);
        cast(&mut game, sorcery, None);
        assert_eq!(game.state.stack.len(), 1);
        let mut off_phase = game.clone();
        off_phase.state.step = Step::Upkeep;
        cast(&mut off_phase, shock, Some(Target::Player(player.other())));
        settle(&mut off_phase);
        assert_eq!(off_phase.state.players[player.index()].life, 20);

        act(&mut game, Action::Pass);
        cast(&mut game, opposing, Some(Target::Player(player)));
        assert_eq!(game.state.stack.len(), 2);
        act(&mut game, Action::Pass);
        cast(&mut game, shock, Some(Target::Player(player.other())));
        assert_eq!(game.state.stack.len(), 4);
        game.state.step = Step::End;
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 19);
    }
}
