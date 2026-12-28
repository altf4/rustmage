//! Restricted mana funding, entry-turn guards, and an affected player's scry.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const RESTRICTED_LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::SourceEnteredThisTurn,
            minimum: 1,
        },
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Choice {
                mask: 31,
                amount: 1,
            },
            quality: &ManaQuality {
                restriction: ManaRestriction::CreatureSpellSubtype("Phyrexian"),
                retention: ManaRetention::Step,
                spell_bonus: ManaSpellBonus::None,
            },
        })],
        targets: TargetPlan::NONE,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn offers_cast(game: &Game, id: CardId) -> bool {
    game.legal_actions().iter().any(|action| match action {
        Action::AnnounceCast { card } | Action::Cast { card, .. } => *card == id,
        _ => false,
    })
}

#[test]
fn current_entry_mana_can_fund_a_creature_of_the_named_type_only() {
    let land = Card::from_name("Crystal Grotto").unwrap();
    let _rules = fixture_rules::activate(&[(land, &RESTRICTED_LAND)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        put(&mut game, player, "Crystal Grotto", Zone::Battlefield);
        game.state.entered_this_turn = None;
        game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 5];
        let creature = put(&mut game, player, "Ovika, Enigma Goliath", Zone::Hand);
        let noncreature = put(&mut game, player, "Nameless Inversion", Zone::Hand);
        let red = put(&mut game, player, "Shock", Zone::Hand);
        put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        assert!(!offers_cast(&game, creature));

        let current = put(&mut game, player, "Crystal Grotto", Zone::Hand);
        act(&mut game, Action::PlayLand { card: current });
        assert!(offers_cast(&game, creature));
        assert!(!offers_cast(&game, noncreature));
        assert!(!offers_cast(&game, red));

        act(
            &mut game,
            Action::ActivateMana {
                card: current,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: [0, 0, 0, 1, 0, 0],
            },
        );
        cast(&mut game, creature, None);
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    }
}

#[test]
fn an_optional_opponent_scry_starts_after_the_controllers_private_scry() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::scry(2),
                Instruction::MayForPlayer {
                    player: PlayerSet::Opponent,
                    skip: 1,
                },
                Instruction::ScryForPlayer {
                    player: PlayerSet::Opponent,
                    amount: 1,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let other = player.other();
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, creature, None);
        for _ in 0..4 {
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.actor(), Some(player));
        assert!(game.observe(player).library_choice.is_some());
        assert!(game.observe(other).library_choice.is_none());
        for _ in 0..2 {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
                )
            });
        }
        assert_eq!(game.actor(), Some(other));
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        assert!(declined.observe(other).library_choice.is_none());
        act(&mut game, Action::ChooseOptional { accept: true });
        assert!(game.observe(other).library_choice.is_some());
        assert!(game.observe(player).library_choice.is_none());
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Bottom,
                    ..
                }
            )
        });
        assert_ne!(
            game.state.players[other.index()].library,
            declined.state.players[other.index()].library
        );
    }
}

#[test]
fn first_multicolored_cast_is_tracked_per_caster_before_an_observer_enters() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::Any,
                filter: CastFilter::FirstMulticolored,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(
                PlayerSet::OtherThanCastingPlayer,
                AmountValue::Fixed(1),
            )],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, player, "Lightning Helix", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(other)));
    settle(&mut game);
    let observer = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, observer, None);
    settle(&mut game);
    let second = put(&mut game, player, "Lightning Helix", Zone::Hand);
    cast(&mut game, second, Some(Target::Player(other)));
    settle(&mut game);
    assert_eq!(game.state.players[other.index()].cards_drawn_this_turn, 0);

    for (name, expected) in [("Shock", 0), ("Lightning Helix", 1), ("Lightning Helix", 1)] {
        let spell = put(&mut game, other, name, Zone::Hand);
        game.state.priority = other;
        cast(&mut game, spell, Some(Target::Player(player)));
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            expected
        );
        assert_eq!(game.state.players[other.index()].cards_drawn_this_turn, 0);
    }
}
