//! The source of a search, its chooser and its library matter independently.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROHIBITION: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentOwnLibrarySearchProhibited],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LibrarySearched {
            relation: CastRelation::Opponent,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};

const FIND_LAND: SearchSpec = SearchSpec {
    filter: SearchFilter::BasicLand,
    maximum: 1,
    destination: SearchDestination::Hand,
    tapped: false,
    reveal: true,
};
const MANDATORY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Search(FIND_LAND),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const OPTIONAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::May { skip: 2 },
            Instruction::SearchWithoutShuffle(FIND_LAND),
            Instruction::ShuffleAfterSearches,
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const ZONES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SearchLibraryAndOrGraveyardToHand(
            SearchFilter::Creature,
        )],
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
fn blocked_own_search_keeps_a_mandatory_shuffle_and_skips_an_optional_search() {
    let provider = named("Hill Giant");
    let mandatory = named("Shock");
    let optional = named("Unsummon");
    let _rules = fixture_rules::activate(&[
        (provider, &PROHIBITION),
        (mandatory, &MANDATORY),
        (optional, &OPTIONAL),
    ]);
    for searcher in [Player::P0, Player::P1] {
        let opponent = searcher.other();
        let mut game = scenario(searcher);
        spawn(&mut game, opponent, provider, Zone::Battlefield);
        let library = game.state.players[searcher.index()].library.clone();
        let first = spawn(&mut game, searcher, optional, Zone::Hand);
        cast(&mut game, first, None);
        let rng = game.state.rng.0;
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.state.rng.0, rng);
        assert_eq!(game.state.players[searcher.index()].library, library);
        assert_eq!(game.state.players[searcher.index()].life, 21);
        let second = spawn(&mut game, searcher, mandatory, Zone::Hand);
        cast(&mut game, second, None);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_ne!(game.state.rng.0, rng);
        assert_eq!(game.state.players[searcher.index()].life, 22);
        assert!(game.state.stack.is_empty(), "no library-search trigger");
        assert_eq!(game.hand_count(searcher), 0);
    }
}

#[test]
fn paired_search_restricts_only_the_causal_controller_searching_their_library() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(provider, &PROHIBITION)]);
    for caster in [Player::P0, Player::P1] {
        let opposite = caster.other();
        for provider_controller in [caster, opposite] {
            let mut game = scenario(caster);
            spawn(&mut game, provider_controller, provider, Zone::Battlefield);
            let card = put(&mut game, caster, "Mountain", Zone::Library);
            let other_card = put(&mut game, opposite, "Island", Zone::Library);
            let spell = put(&mut game, caster, "Scheming Symmetry", Zone::Hand);
            announce(
                &mut game,
                spell,
                &[Target::Player(opposite), Target::Player(caster)],
            );
            pass_pair(&mut game);
            if provider_controller == caster {
                assert_eq!(game.semantic_actor(), Some(caster));
                assert!(game.observe(caster).search_choice.is_some());
                assert!(game.observe(opposite).search_choice.is_none());
                act(&mut game, Action::ChooseSearch { card });
                act(&mut game, Action::FinishSearch);
            }
            assert_eq!(game.semantic_actor(), Some(opposite));
            assert!(game.observe(opposite).search_choice.is_some());
            assert!(game.observe(caster).search_choice.is_none());
            reject(&mut game, Action::ChooseSearch { card });
            act(&mut game, Action::ChooseSearch { card: other_card });
            act(&mut game, Action::FinishSearch);
            assert_eq!(
                game.observe(opposite).known_library_top[opposite.index()]
                    .unwrap()
                    .object,
                game.object_ref(other_card)
            );
            let known = game.observe(caster).known_library_top[caster.index()];
            if provider_controller == caster {
                assert_eq!(known.unwrap().object, game.object_ref(card));
                assert_eq!(game.state.stack.len(), 1, "the opposing player searched");
            } else {
                assert!(known.is_none());
                assert!(
                    game.state.stack.is_empty(),
                    "the opposing player could not search"
                );
            }
        }
    }
}

#[test]
fn blocked_library_facet_leaves_a_legal_graveyard_search_and_indexed_continuation() {
    let provider = named("Hill Giant");
    let zones = named("Shock");
    let _rules = fixture_rules::activate(&[(provider, &PROHIBITION), (zones, &ZONES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    spawn(&mut game, opponent, provider, Zone::Battlefield);
    let library = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let graveyard = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let spell = spawn(&mut game, player, zones, Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let first = game.snapshot();
    for graveyard in [false, true] {
        reject(
            &mut game,
            Action::ChooseSearchZones {
                library: true,
                graveyard,
            },
        );
    }
    let only_graveyard = Action::ChooseSearchZones {
        library: false,
        graveyard: true,
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == only_graveyard)
        .unwrap();
    act(&mut game, only_graveyard);
    let raw = game.snapshot();
    game.restore(&first).unwrap();
    game.apply_index(player, game.revision(), index).unwrap();
    assert!(game.snapshot() == raw);
    reject(&mut game, Action::ChooseSearch { card: library });
    assert!(
        game.observe(player)
            .zone_search
            .unwrap()
            .cards
            .unwrap()
            .iter()
            .all(|card| card.reference.card != library)
    );
    assert!(game.observe(opponent).zone_search.unwrap().cards.is_none());
    act(&mut game, Action::ChooseSearch { card: graveyard });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(graveyard).zone, Zone::Hand);
    assert_eq!(game.top_library_card(player), Some(library));
}

#[test]
fn a_targeted_optional_search_checks_the_searcher_against_the_effect_controller() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(provider, &PROHIBITION)]);
    for searcher in [Player::P0, Player::P1] {
        for own_effect in [true, false] {
            let defender = searcher.other();
            let caster = if own_effect { searcher } else { defender };
            let mut game = scenario(searcher);
            spawn(&mut game, defender, provider, Zone::Battlefield);
            let attacker = put(&mut game, searcher, "Bear Cub", Zone::Battlefield);

            game.begin_step(Step::BeginCombat);
            pass_pair(&mut game);
            act(&mut game, Action::Attack { card: attacker });
            act(&mut game, Action::FinishAttackers);
            assert_eq!(game.actor(), Some(searcher));
            if !own_effect {
                act(&mut game, Action::Pass);
            }
            game.state.players[caster.index()].mana = [8; 6];
            let settle_spell = put(&mut game, caster, "Settle the Wreckage", Zone::Hand);
            let unchanged = game.state.players[searcher.index()].library.clone();
            let rng = game.state.rng.0;
            cast(&mut game, settle_spell, Some(Target::Player(searcher)));
            pass_pair(&mut game);
            assert_eq!(game.object_view(attacker).zone, Zone::Exile);
            if own_effect {
                assert_eq!(game.state.pending, Pending::Priority);
                assert_eq!(game.state.rng.0, rng);
                assert_eq!(game.state.players[searcher.index()].library, unchanged);
            } else {
                assert!(
                    matches!(game.state.pending, Pending::EffectOptional { player, .. } if player == searcher)
                );
                act(&mut game, Action::ChooseOptional { accept: true });
                let basic = game.observe(searcher).search_choice.unwrap().cards[0].id;
                act(&mut game, Action::ChooseSearch { card: basic });
                act(&mut game, Action::FinishSearch);
                assert_eq!(game.object_view(basic).zone, Zone::Battlefield);
                assert!(game.object_view(basic).tapped);
                assert_ne!(game.state.rng.0, rng);
            }
        }
    }
}

#[test]
fn a_prohibited_optional_search_preserves_the_library_and_executes_its_fallback() {
    let provider = named("Hill Giant");
    let _rules = fixture_rules::activate(&[(provider, &PROHIBITION)]);
    for searcher in [Player::P0, Player::P1] {
        let mut game = scenario(searcher);
        spawn(&mut game, searcher.other(), provider, Zone::Battlefield);
        let courier = put(&mut game, searcher, "Courier of Comestibles", Zone::Hand);
        let library = game.state.players[searcher.index()].library.clone();
        let rng = game.state.rng.0;
        cast(&mut game, courier, None);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.state.rng.0, rng);
        assert_eq!(game.state.players[searcher.index()].library, library);
        assert_eq!(
            game.observe(searcher)
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == searcher
                        && object.is_token()
                        && object.has_subtype("Food")
                })
                .count(),
            1,
        );
    }
}
