//! Private find, public opponent assignment, and zone changes before the final shuffle.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CONTESTED: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchDifferentNames(SearchSpec {
                filter: SearchFilter::NotNamed("Hill Giant"),
                maximum: 2,
                destination: SearchDestination::OpponentChosenHandRestGraveyard,
                tapped: false,
                reveal: true,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
fn offer(g: &mut Game, p: Player) {
    let card = put(g, p, "Hill Giant", Zone::Hand);
    cast(g, card, None);
    for _ in 0..4 {
        act(g, Action::Pass);
    }
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    );
}
fn assert_shuffle(g: &Game, p: Player, order: &[CardId], state: rustmage_core::rng::Rng) {
    assert_eq!(g.state.players[p.index()].library.as_slice(), order);
    assert_eq!(g.state.rng, state);
}
#[test]
fn declining_avoids_the_search_and_zero_or_one_found_card_shuffles_only_after_the_destination() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CONTESTED)]);
    for count in [0, 1] {
        let p = Player::P1;
        let mut g = scenario(p);
        let a = put(&mut g, p, "Opt", Zone::Library);
        let named = put(&mut g, p, "Hill Giant", Zone::Library);
        offer(&mut g, p);
        let original = g.state.players[p.index()].library.clone();
        let rng = g.state.rng;
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_shuffle(&decline, p, &original, rng);
        act(&mut g, Action::ChooseOptional { accept: true });
        reject(&mut g, Action::ChooseSearch { card: named });
        if count == 1 {
            act(&mut g, Action::ChooseSearch { card: a });
        }
        assert!(g.observe(p.other()).zone_reveals.is_empty());
        let mut expected: Vec<_> = original
            .into_iter()
            .filter(|&id| count == 0 || id != a)
            .collect();
        let mut expected_rng = rng;
        expected_rng.shuffle(&mut expected);
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert!(g.observe(p.other()).search_distribution.is_none());
        assert_eq!(
            g.object_view(a).zone,
            if count == 1 {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
        assert_eq!(
            g.observe(p.other()).known_hand.contains(&g.object_ref(a)),
            count == 1
        );
        assert_shuffle(&g, p, &expected, expected_rng);
    }
}
#[test]
fn only_the_two_distinct_found_cards_are_revealed_and_either_opponent_assignment_can_be_replayed() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CONTESTED)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let a = put(&mut g, p, "Opt", Zone::Library);
    let dup = put(&mut g, p, "Opt", Zone::Library);
    let b = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let hidden = put(&mut g, p, "Divination", Zone::Library);
    offer(&mut g, p);
    act(&mut g, Action::ChooseOptional { accept: true });
    act(&mut g, Action::ChooseSearch { card: a });
    reject(&mut g, Action::ChooseSearch { card: dup });
    act(&mut g, Action::ChooseSearch { card: b });
    assert!(g.observe(q).search_choice.is_none() && g.observe(q).zone_reveals.is_empty());
    let mut expected: Vec<_> = g.state.players[p.index()]
        .library
        .iter()
        .copied()
        .filter(|id| ![a, b].contains(id))
        .collect();
    let mut expected_rng = g.state.rng;
    expected_rng.shuffle(&mut expected);
    let exact = [g.object_ref(a), g.object_ref(b)];
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.actor(), Some(q));
    for viewer in [p, q] {
        let obs = g.observe(viewer);
        let public = obs.search_distribution.unwrap();
        assert!(obs.search_choice.is_none());
        assert_eq!(obs.zone_reveals.len(), 2);
        assert_eq!(
            public
                .candidates
                .iter()
                .map(|v| v.reference)
                .collect::<Vec<_>>(),
            exact
        );
        assert_eq!(
            (public.hand_count, public.graveyard_count),
            (Some(1), Some(1))
        );
    }
    let unrelated = g.object_ref(hidden);
    reject(&mut g, Action::ChooseSearchHand { object: unrelated });
    reject(&mut g, Action::ChooseSearchShuffle { object: exact[0] });
    reject(&mut g, Action::FinishSearch);
    let root = g.snapshot();
    for (which, hand) in exact.into_iter().enumerate() {
        let action = Action::ChooseSearchHand { object: hand };
        let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
        let mut indexed = g.clone();
        indexed.apply_index(q, g.revision(), index).unwrap();
        act(&mut g, action);
        assert_eq!(g.snapshot(), indexed.snapshot());
        settle(&mut g);
        assert_eq!(g.object_view(hand.card).zone, Zone::Hand);
        assert!(g.observe(q).known_hand.contains(&g.object_ref(hand.card)));
        assert_eq!(g.object_view(exact[1 - which].card).zone, Zone::Graveyard);
        assert_shuffle(&g, p, &expected, expected_rng);
        g.restore(&root).unwrap();
    }
    for disappeared in [1, 2] {
        let mut stale = g.clone();
        for object in exact.iter().take(disappeared) {
            stale.move_object(object.card, Zone::Exile);
            stale.move_object(object.card, Zone::Library);
            let new = stale.object_ref(object.card);
            reject(&mut stale, Action::ChooseSearchHand { object: new });
            reject(&mut stale, Action::ChooseSearchHand { object: *object });
        }
        if disappeared == 2 {
            act(&mut stale, Action::FinishSearch);
        } else {
            act(&mut stale, Action::ChooseSearchHand { object: exact[1] });
        }
        settle(&mut stale);
        for object in exact.iter().take(disappeared) {
            assert_eq!(stale.object_view(object.card).zone, Zone::Library);
        }
    }
}
