//! Shared white and artifact rules exercised through owned games.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EXILE_PREFIX: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::ExileTargetLibraryUntilInstantSorceryCastAndBottom],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn activate_exile_prefix(game: &mut Game, player: Player, wand: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: wand,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    pay(game);
}

fn resolve_top(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn opponent_exile_prefix_can_cast_the_exact_hit_or_return_it_with_the_rest() {
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let own_library = game.state.players[player.index()].library.clone();
        let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
        let deeper_spell = put(&mut game, opponent, "Shock", Zone::Library);
        let hit = put(&mut game, opponent, "Opt", Zone::Library);
        let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Library);
        let land = put(&mut game, opponent, "Island", Zone::Library);
        activate_exile_prefix(&mut game, player, wand);
        resolve_top(&mut game);

        assert_eq!(game.actor(), Some(player));
        for viewer in [Player::P0, Player::P1] {
            let view = game.observe(viewer);
            for id in [hit, creature, land] {
                assert!(view.objects.iter().any(|object| {
                    object.id == id && object.zone == Zone::Exile && object.owner == opponent
                }));
            }
            assert!(!view.objects.iter().any(|object| object.id == deeper_spell));
        }
        let offer = Action::CastExiledDuringResolution {
            object: game.object_ref(hit),
            face: CastFace::Normal,
        };
        assert!(game.legal_actions().contains(&offer));

        let before = game.snapshot();
        let revision = game.revision();
        let decline = Action::FinishResolutionCasts;
        let decline_index = game
            .legal_actions()
            .iter()
            .position(|a| *a == decline)
            .unwrap();
        let mut raw = game.clone();
        let mut indexed = game.clone();
        act(&mut raw, decline);
        indexed
            .apply_index(player, revision, decline_index)
            .unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(game.snapshot(), before);
        let bottom = &raw.state.players[opponent.index()].library[..3];
        assert!([hit, creature, land].iter().all(|id| bottom.contains(id)));
        assert_eq!(raw.top_library_card(opponent), Some(deeper_spell));
        assert_eq!(raw.state.players[player.index()].library, own_library);

        act(&mut game, offer);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
        }
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut game, Action::FinishResolutionCasts);
        }
        assert_eq!(game.object_view(hit).zone, Zone::Stack);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.controller, player);
        assert_eq!(packet.cast.unwrap().payment, [0; 6]);
        let bottom = &game.state.players[opponent.index()].library[..2];
        assert!(bottom.contains(&creature) && bottom.contains(&land));
        assert_eq!(game.top_library_card(opponent), Some(deeper_spell));
    }
}

#[test]
fn opponent_exile_prefix_without_an_instant_or_sorcery_returns_the_entire_library() {
    let artifact = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(artifact, &EXILE_PREFIX)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let wand = spawn(&mut game, player, artifact, Zone::Battlefield);
    let own_library = game.state.players[player.index()].library.clone();
    let mut expected = game.state.players[opponent.index()].library.to_vec();
    activate_exile_prefix(&mut game, player, wand);
    let mut branched = game.clone();
    resolve_top(&mut game);
    resolve_top(&mut branched);

    assert_eq!(game.snapshot(), branched.snapshot());
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[player.index()].library, own_library);
    let mut actual = game.state.players[opponent.index()].library.to_vec();
    expected.sort_unstable();
    actual.sort_unstable();
    assert_eq!(actual, expected);
    for id in expected {
        let object = game.object_view(id);
        assert_eq!(object.zone, Zone::Library);
        assert_eq!(object.owner, opponent);
    }
}
