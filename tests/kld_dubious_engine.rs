//! Frozen private look, real face-up exile, and the opponent's exact deployment.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const CHALLENGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[
            Instruction::SelectLibraryToExileRemember(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(2),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::Shuffle,
                },
                look: LibraryLook::Fixed(10),
                destination: LibraryPickDestination::Exile,
                public: false,
                maximum_mana_value: None,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::DeployRememberedExileUnderChooser,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::ANY,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(0),
            },
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn cast_challenge(game: &mut Game, player: Player) {
    let card = put(game, player, "Cultivate", Zone::Hand);
    cast(game, card, Some(Target::Player(player.other())));
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(
        game.decision_kind(),
        Some(DecisionKind::EffectLibrarySelection)
    );
}

#[test]
fn an_opponent_gets_one_of_the_actual_exiles_before_the_rest_enter() {
    let _rules = fixture_rules::activate(&[(named("Cultivate"), &CHALLENGE)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        put(&mut game, opponent, "Aven Mindcensor", Zone::Battlefield);
        let ashiok = put(
            &mut game,
            opponent,
            "Ashiok, Dream Render",
            Zone::Battlefield,
        );
        game.add_counter(ashiok, CounterKind::Loyalty, 5);
        let unrelated = put(&mut game, player, "Grizzly Bears", Zone::Exile);
        let too_deep = put(&mut game, player, "Grizzly Bears", Zone::Library);
        for _ in 0..7 {
            put(&mut game, player, "Mountain", Zone::Library);
        }
        let first = put(&mut game, player, "Containment Priest", Zone::Library);
        let second = put(&mut game, player, "Hill Giant", Zone::Library);
        let miss = put(&mut game, player, "Island", Zone::Library);
        cast_challenge(&mut game, player);
        let own = game.observe(player).library_selection.unwrap();
        assert_eq!(own.remaining.len(), 10);
        assert_eq!(
            own.candidates,
            [second, first].map(|id| game.object_ref(id))
        );
        assert!(game.observe(opponent).library_selection.is_none());
        assert!(game.observe(opponent).zone_reveals.is_empty());
        for card in [too_deep, miss] {
            reject(&mut game, Action::SelectLibrary { card });
        }
        let mut expected_rng = game.state.rng;
        let mut expected_library = game.state.players[player.index()].library.to_vec();
        expected_library.retain(|id| ![first, second].contains(id));
        expected_rng.shuffle(&mut expected_library);
        let private = game.snapshot();
        let choose_first = Action::SelectLibrary { card: first };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == choose_first)
            .unwrap();
        let mut alternate = game.clone();
        alternate
            .apply_index(player, alternate.revision(), index)
            .unwrap();
        act(&mut game, choose_first);
        assert_eq!(alternate.snapshot(), game.snapshot());
        alternate.restore(&private).unwrap();
        act(&mut game, Action::SelectLibrary { card: second });
        act(&mut game, Action::FinishLibrarySelection);

        assert_eq!(game.actor(), Some(opponent));
        assert_eq!(game.decision_kind(), Some(DecisionKind::EffectChoice));
        assert_eq!(game.state.rng, expected_rng);
        assert_eq!(
            game.state.players[player.index()].library.as_slice(),
            expected_library.as_slice()
        );
        let first = game.object_ref(first);
        let second = game.object_ref(second);
        for viewer in [player, opponent] {
            let view = game.observe(viewer);
            assert!(view.library_selection.is_none());
            for object in [first, second] {
                assert!(
                    view.objects
                        .iter()
                        .any(|row| row.reference == object && row.zone == Zone::Exile)
                );
            }
        }
        let wrong = Action::ChooseEffectObject {
            object: game.object_ref(unrelated),
        };
        reject(&mut game, wrong);
        let selected = Action::ChooseEffectObject { object: first };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == selected)
            .unwrap();
        let public = game.snapshot();
        let mut fork = game.clone();
        fork.apply_index(opponent, game.revision(), index).unwrap();
        act(&mut game, selected);
        assert_eq!(fork.snapshot(), game.snapshot());
        assert_eq!(game.object_view(first.card).controller, opponent);
        assert_eq!(game.object_view(first.card).zone, Zone::Battlefield);
        assert_eq!(game.object_view(second.card).zone, Zone::Exile);
        assert_eq!(game.state.rng, expected_rng);

        fork.restore(&public).unwrap();
        act(&mut fork, Action::DeclineEffectPayment);
        for object in [first, second] {
            let view = fork.object_view(object.card);
            assert_eq!((view.zone, view.controller), (Zone::Battlefield, player));
        }
        assert_eq!(fork.object_view(unrelated).zone, Zone::Exile);
    }
}

#[test]
fn zero_or_one_selection_uses_the_same_full_shuffle() {
    let _rules = fixture_rules::activate(&[(named("Cultivate"), &CHALLENGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Grizzly Bears", Zone::Library);
    cast_challenge(&mut game, player);
    let mut zero = game.clone();
    let mut rng = zero.state.rng;
    let mut cards = zero.state.players[player.index()].library.to_vec();
    rng.shuffle(&mut cards);
    act(&mut zero, Action::FinishLibrarySelection);
    assert_eq!(zero.state.rng, rng);
    assert_eq!(
        zero.state.players[player.index()].library.as_slice(),
        cards.as_slice()
    );
    assert_eq!(zero.object_view(card).zone, Zone::Library);
    assert_eq!(zero.decision_kind(), Some(DecisionKind::Priority));

    let mut rng = game.state.rng;
    let mut cards = game.state.players[player.index()].library.to_vec();
    cards.retain(|&id| id != card);
    rng.shuffle(&mut cards);
    act(&mut game, Action::SelectLibrary { card });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.state.rng, rng);
    assert_eq!(
        game.state.players[player.index()].library.as_slice(),
        cards.as_slice()
    );
    assert_eq!(game.actor(), Some(player.other()));
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    act(&mut game, Action::DeclineEffectPayment);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert_eq!(game.object_view(card).controller, player);
}
