//! A private opponent-library selection with lasting exact cast-only permission.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const CHOOSE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::SelectPlayerLibraryFaceDownCast {
            player: PlayerSet::Targeted,
            look: 4,
        }],
    }],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn private_library_cast_only_choice_randomizes_the_other_three_and_tracks_exact_exile() {
    let proxy = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(proxy, &CHOOSE)]);
    let mut game = scenario(P);
    let untouched = game.state.players[Q.index()].library.to_vec();
    let land = put(&mut game, Q, "Island", Zone::Library);
    let chosen = put(&mut game, Q, "Shock", Zone::Library);
    let keep = put(&mut game, Q, "Essence Scatter", Zone::Library);
    let top = put(&mut game, Q, "Murder", Zone::Library);
    let source = spawn(&mut game, P, proxy, Zone::Hand);
    cast(&mut game, source, None);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    passes(&mut game);

    let visible = game.observe(P).library_selection.unwrap();
    assert_eq!(visible.minimum, 1);
    assert_eq!(visible.maximum, 1);
    let looked = visible
        .remaining
        .iter()
        .map(|object| object.id)
        .collect::<Vec<_>>();
    assert_eq!(looked, [top, keep, chosen, land]);
    assert!(game.observe(Q).library_selection.is_none());
    reject(&mut game, Action::FinishLibrarySelection);
    reject(&mut game, Action::SelectLibrary { card: untouched[0] });
    assert_eq!(
        game.apply(Q, Action::SelectLibrary { card: chosen }),
        Err(Error::WrongActor)
    );

    let mut land_branch = game.clone();
    act(&mut land_branch, Action::SelectLibrary { card: land });
    act(&mut land_branch, Action::FinishLibrarySelection);
    let land_ref = land_branch.object_ref(land);
    assert!(land_branch.exiled_face_down(land_ref));
    reject(&mut land_branch, Action::PlayLand { card: land });
    reject(&mut land_branch, Action::AnnounceExile { card: land });

    act(&mut game, Action::SelectLibrary { card: chosen });
    let action = Action::FinishLibrarySelection;
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, revision, index).unwrap();
    let mut rng = game.state.rng;
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let mut bottom = [top, keep, land];
    rng.shuffle(&mut bottom);
    let expected = bottom
        .into_iter()
        .rev()
        .chain(untouched)
        .collect::<Vec<_>>();
    assert_eq!(game.state.players[Q.index()].library.to_vec(), expected);
    assert_eq!(game.state.rng, rng);

    let exiled = game.object_ref(chosen);
    assert!(game.exiled_face_down(exiled));
    assert!(
        game.observe(P)
            .objects
            .iter()
            .any(|object| object.reference == exiled)
    );
    assert!(
        !game
            .observe(Q)
            .objects
            .iter()
            .any(|object| object.reference == exiled)
    );
    game.move_object(source, Zone::Graveyard);
    let mut stale = game.clone();
    stale.move_object(chosen, Zone::Hand);
    stale.move_object(chosen, Zone::Exile);
    reject(&mut stale, Action::AnnounceExile { card: chosen });

    game.state.players[P.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceExile { card: chosen });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
    assert_eq!(game.object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(game.object_view(chosen).owner, Q);
}
