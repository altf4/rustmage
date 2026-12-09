//! Declared nonmana discard X selects an exact, immediate land and free-spell cohort.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            colored: [0, 0, 3, 0, 0, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::DiscardXCards(None),
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::ExileTargetTopPlayFree(AmountValue::ChosenX)],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn pay_packet(game: &mut Game, selected: &[CardId]) {
    let mut next = 0;
    for _ in 0..15 {
        if game.state.announcing.is_none() {
            assert_eq!(next, selected.len());
            return;
        }
        if matches!(game.state.pending, Pending::AdditionalCost { .. }) {
            let choice = Action::ChooseAdditionalCost {
                object: game.object_ref(selected[next]),
            };
            assert!(
                game.observe(game.actor().unwrap().other())
                    .additional_cost
                    .is_none()
            );
            act(game, choice);
            next += 1;
        } else {
            choose(game, |action| {
                matches!(
                    action,
                    Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::BeginOrderedCosts
                        | Action::FinishTargets
                )
            });
        }
    }
    panic!("cost payment did not complete");
}

#[test]
fn choose_x_before_the_target_and_pay_exact_discards_for_a_private_owned_branch() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let player = Player::P1;
    let opp = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let costs =
        ["Swamp", "Forest", "Mountain"].map(|name| put(&mut game, player, name, Zone::Hand));
    let not_in_offer = put(&mut game, opp, "Hill Giant", Zone::Exile);
    let land = put(&mut game, opp, "Forest", Zone::Library);
    let another_land = put(&mut game, opp, "Island", Zone::Library);
    let conviction = put(&mut game, opp, "Corrupted Conviction", Zone::Library);
    game.state.players[player.index()].mana = [0, 0, 3, 0, 0, 4];

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 3
        }]
    );
    reject(&mut game, Action::ChooseX { value: 4 });
    let save = game.snapshot();
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    act(
        &mut zero,
        Action::ChooseTarget {
            target: Target::Player(opp),
        },
    );
    pay_packet(&mut zero, &[]);
    settle(&mut zero);
    assert_eq!(zero.object_view(conviction).zone, Zone::Library);
    assert_eq!(zero.state.players[player.index()].mana, [0; 6]);

    let revision = game.revision();
    let x = Action::ChooseX { value: 3 };
    let index = game.legal_actions().iter().position(|a| *a == x).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, x);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&save).unwrap();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opp),
        },
    );
    pay_packet(&mut game, &costs);
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .paid_additional_cost
            .as_ref()
            .unwrap()
            .count,
        3
    );
    assert!(
        costs
            .iter()
            .all(|id| game.object_view(*id).zone == Zone::Graveyard)
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player });

    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    for id in [conviction, land, another_land] {
        assert_eq!(decline.object_view(id).zone, Zone::Exile);
    }
    reject(&mut decline, Action::PlayLand { card: land });
    let cast = |g: &Game, id| Action::CastExiledDuringResolution {
        object: g.object_ref(id),
        face: CastFace::Normal,
    };
    let stale = cast(&game, not_in_offer);
    reject(&mut game, stale);
    let mut off_turn = game.clone();
    off_turn.state.active = opp;
    reject(&mut off_turn, Action::PlayLand { card: land });
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).controller, player);
    assert_eq!(game.object_view(land).owner, opp);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player });
    reject(&mut game, Action::PlayLand { card: another_land });
    let start = cast(&game, conviction);
    act(&mut game, start);
    pay_packet(&mut game, &[other]);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    let paid = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(paid.origin, Zone::Exile);
    assert_eq!(paid.payment, [0; 6]);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(another_land).zone, Zone::Exile);
}
