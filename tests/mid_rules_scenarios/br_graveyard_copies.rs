use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const COHORT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 4 | 8,
                relation: 0,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: 3,
            },
            min: 0,
            max: 3,
        }),
        &[Instruction::ExileTargetsCopyCastFree],
    ),
    ..CardRules::EMPTY
};

fn cast_copy(object: ObjectRef) -> Action {
    Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    }
}

#[test]
fn graveyard_targets_are_exiled_together_then_their_copies_can_be_cast_in_any_order() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &COHORT)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let offer = put(&mut g, p, "Divination", Zone::Hand);
        let shock = put(&mut g, p, "Shock", Zone::Graveyard);
        let strike = put(&mut g, p, "Lightning Strike", Zone::Graveyard);
        let eaten = put(&mut g, p, "Eaten Alive", Zone::Graveyard);
        let _victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        announce(
            &mut g,
            offer,
            &[
                Target::Card(shock),
                Target::Card(strike),
                Target::Card(eaten),
            ],
        );
        g.state.players[p.index()].mana = [0; 6];
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        for original in [shock, strike, eaten] {
            assert_eq!(g.object_view(original).zone, Zone::Exile);
            let object = g.object_ref(original);
            reject(&mut g, cast_copy(object));
        }
        let copies = g.observe(p).resolution_free_casts.unwrap().remaining;
        assert_eq!(copies.len(), 3);
        let copy = |name: &str| {
            *copies
                .iter()
                .find(|object| g.object_view(object.card).card == Card::from_name(name).unwrap())
                .unwrap()
        };
        let (a, b, c) = (copy("Shock"), copy("Lightning Strike"), copy("Eaten Alive"));
        reject(&mut g, cast_copy(c)); // Additional sacrifice or 3B is still mandatory.
        let saved = g.snapshot();
        for order in [[a, b], [b, a]] {
            let mut branch = g.clone();
            for object in order {
                act(&mut branch, cast_copy(object));
                act(
                    &mut branch,
                    Action::ChooseTarget {
                        target: Target::Player(p.other()),
                    },
                );
                if matches!(branch.state.pending, Pending::PayCosts { .. }) {
                    pay(&mut branch);
                }
                assert_eq!(
                    branch.state.stack.last().unwrap().cast.unwrap().payment,
                    [0; 6]
                );
            }
            act(&mut branch, Action::FinishResolutionCasts);
            assert_eq!(branch.object_view(c.card).zone, Zone::Outside);
            settle(&mut branch);
            assert_eq!(branch.state.players[p.other().index()].life, 15);
            assert_eq!(branch.object_view(shock).zone, Zone::Exile);
            branch.restore(&saved).unwrap();
            assert!(branch.legal_actions().contains(&cast_copy(a)));
        }
    }
}

#[test]
fn legal_cards_still_in_graveyard_are_copied_there_and_illegal_targets_are_ignored() {
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
        }
    }
    let _clear = Clear;
    let _rules = fixture_rules::activate(&[(Card::Divination, &COHORT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let offer = put(&mut g, p, "Divination", Zone::Hand);
    let shock = put(&mut g, p, "Shock", Zone::Graveyard);
    let opt = put(&mut g, p, "Opt", Zone::Graveyard);
    let stale = put(&mut g, p, "Eaten Alive", Zone::Graveyard);
    announce(
        &mut g,
        offer,
        &[Target::Card(shock), Target::Card(opt), Target::Card(stale)],
    );
    g.move_object(stale, Zone::Hand);
    g.move_object(stale, Zone::Graveyard);
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(Some(g.object_ref(shock))));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let copies = g.observe(p).resolution_free_casts.unwrap().remaining;
    assert_eq!(copies.len(), 2);
    let c = *copies
        .iter()
        .find(|o| g.object_view(o.card).card == Card::Shock)
        .unwrap();
    assert_eq!(g.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(g.object_view(c.card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(opt).zone, Zone::Exile);
    assert_eq!(g.object_view(stale).zone, Zone::Graveyard);
    act(&mut g, cast_copy(c));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Graveyard
    );
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}
