//! Turn-qualified grants to the live creature or planeswalker type union.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::{
        characteristic_query::CharacteristicQuery,
        funding::{FundingGoal, FundingState},
        *,
    },
};

const KIND_MASK: u16 = 1 | 64;

const SORIN: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledPermanentKeywordsOnYourTurn {
                kinds: KIND_MASK,
                keywords: Keywords::LIFELINK,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            loyalty: Some(2),
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[Instruction::Damage(1)],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn walker(game: &mut Game, player: Player, name: &str) -> CardId {
    let card = put(game, player, name, Zone::Battlefield);
    game.add_counter(card, CounterKind::Loyalty, 4);
    card
}

#[test]
fn lifelink_matches_live_creatures_and_walkers_for_the_controllers_turn_in_both_worlds() {
    let source_card = Card::from_name("Vivien, Arkbow Ranger").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &SORIN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = walker(&mut game, player, "Vivien, Arkbow Ranger");
        let other_walker = walker(&mut game, player, "Ajani, Caller of the Pride");
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let dual = walker(&mut game, player, "Ob Nixilis, the Adversary");
        let artifact = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        let opposite = walker(&mut game, player.other(), "Ajani, Caller of the Pride");
        game.change_object_form(
            game.object_ref(dual),
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((4, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            characteristic_layers::AnimationTypeMode::AddCreature,
        );
        assert_eq!(game.current_kinds(dual) & KIND_MASK, KIND_MASK);

        for active in [player, player.other()] {
            game.state.active = active;
            let goal = FundingGoal {
                actor: active,
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            };
            let projected = FundingState::from_game(&game, &goal);
            let projected_query = CharacteristicQuery::in_world(&projected);
            let query = game.characteristic_query();
            for id in [source, other_walker, creature, dual, artifact, opposite] {
                let expected = active == player && id != artifact && id != opposite;
                assert_eq!(query.keywords(id).contains(Keywords::LIFELINK), expected);
                assert_eq!(
                    projected_query.keywords(id).contains(Keywords::LIFELINK),
                    expected
                );
            }
        }
    }
}

#[test]
fn the_departed_walker_uses_its_last_known_lifelink_when_its_ability_deals_damage() {
    let source_card = Card::from_name("Vivien, Arkbow Ranger").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &SORIN)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = walker(&mut game, player, "Vivien, Arkbow Ranger");
        let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let removal = put(&mut game, opponent, "Hero's Downfall", Zone::Hand);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 6);
        act(&mut game, Action::Pass);
        assert_eq!(game.semantic_actor(), Some(opponent));
        cast(&mut game, removal, Some(Target::Card(source)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert!(!game.keywords(creature).contains(Keywords::LIFELINK));
        settle(&mut game);
        assert_eq!(game.observe(player).players[player.index()].life, 21);
        assert_eq!(game.observe(player).players[opponent.index()].life, 19);
    }
}

#[test]
fn own_turn_keyword_grant_stays_within_the_linear_whole_board_budget() {
    let source_card = Card::from_name("Vivien, Arkbow Ranger").unwrap();
    let _rules = fixture_rules::activate(&[(source_card, &SORIN)]);
    let player = Player::P0;
    for count in [40, 171] {
        let mut game = scenario(player);
        let source = walker(&mut game, player, "Vivien, Arkbow Ranger");
        let recipients: Vec<_> = (0..count)
            .map(|_| put(&mut game, player, "Grizzly Bears", Zone::Battlefield))
            .collect();
        for attacking in [false, true] {
            if attacking {
                for &card in &recipients {
                    game.state.attackers.push(Attacker {
                        card,
                        defender: Some(CombatDefender::Player(player.other())),
                        blocked: false,
                    });
                }
            }
            let budget = 200 * game.state.objects.len();
            Game::limit_next_legality_check(budget);
            let evaluated = game
                .check_work(|| ability_evaluation::evaluate_abilities(&game))
                .expect("full evaluation stays within the board allowance");
            Game::limit_next_legality_check(budget);
            game.check_work(|| {
                let query = game.characteristic_query();
                for &id in &recipients {
                    assert!(query.keywords(id).contains(Keywords::LIFELINK));
                    assert!(
                        evaluated.result.objects[id as usize]
                            .keywords
                            .contains(Keywords::LIFELINK)
                    );
                }
            })
            .expect("one characteristic query stays within the board allowance");
        }
        game.move_object(source, Zone::Graveyard);
        let query = game.characteristic_query();
        assert!(
            recipients
                .iter()
                .all(|&id| !query.keywords(id).contains(Keywords::LIFELINK))
        );
    }
}
