//! Immediate spell permissions for a player who does not own the card.
use super::d_library::{P, Q, passes, play, target, use_ability};
use crate::flows;
use crate::support::*;
use crate::thb::{aim, branch, pay_card};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const MUSE: &str = "Ashiok, Nightmare Muse";
const ALLURE: &str = "Allure of the Unknown";

pub(super) fn walker(name: &str, initial: u64) -> (Game, CardId) {
    let mut g = scenario(P);
    let id = play(&mut g, name, None);
    settle(&mut g);
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), initial);
    (g, id)
}

fn free(g: &Game, card: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

fn exile(g: &mut Game, card: CardId) {
    branch(g, Action::SelectLibrary { card });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch(g, Action::FinishLibrarySelection);
    }
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.actor(), Some(Q));
}

#[test]
fn allure_reveals_six_and_gives_only_the_opponent_one_immediate_free_cast() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Plains", Zone::Library);
    let other = put(&mut g, P, "Shock", Zone::Library);
    let card = put(&mut g, P, "Hill Giant", Zone::Library);
    let extra = put(&mut g, Q, "Bear Cub", Zone::Exile);
    g.state.players[Q.index()].mana = [0; 6];
    play(&mut g, ALLURE, None);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    for viewer in [P, Q] {
        let v = g.observe(viewer);
        assert_eq!(v.zone_reveals.len(), 6);
        let pick = v.library_selection.unwrap();
        assert_eq!(pick.candidates, [g.object_ref(card), g.object_ref(other)]);
        assert_eq!((pick.minimum, pick.maximum), (1, 1));
    }
    reject(&mut g, Action::SelectLibrary { card: land });
    reject(&mut g, Action::FinishLibrarySelection);
    exile(&mut g, card);
    assert_eq!(g.hand_count(P), 5);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(other)));
    let forbidden = free(&g, extra);
    reject(&mut g, forbidden);
    let offer = free(&g, card);
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    reject(&mut decline, offer.clone());
    assert_eq!(decline.object_view(card).zone, Zone::Exile);
    branch(&mut g, offer);
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    let permanent = g.object_view(card);
    assert_eq!(
        (permanent.zone, permanent.owner, permanent.controller),
        (Zone::Battlefield, P, Q)
    );
}

#[test]
fn allure_takes_a_short_all_land_library_and_free_spells_still_cost_sacrifices() {
    let mut g = scenario(P);
    for _ in 0..5 {
        let top = g.top_library_card(P).unwrap();
        g.move_object(top, Zone::Graveyard);
    }
    let mut short = g.clone();
    play(&mut short, ALLURE, None);
    settle(&mut short);
    assert_eq!(short.hand_count(P), 3);
    assert_eq!(short.observe(Q).known_hand.len(), 3);
    assert_eq!(short.top_library_card(P), None);
    let victim = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let fodder = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = put(&mut g, P, "Bone Splinters", Zone::Library);
    play(&mut g, ALLURE, None);
    passes(&mut g);
    exile(&mut g, card);
    assert_eq!(g.hand_count(P), 3);
    let cast = free(&g, card);
    branch(&mut g, cast);
    aim(&mut g, Target::Card(victim));
    let object = g.object_ref(victim);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    pay_card(&mut g, fodder);
    pay(&mut g);
    assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
    assert!(g.on_battlefield(victim));
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn muse_creates_a_nightmare_with_its_own_attack_trigger() {
    let (mut g, id) = walker(MUSE, 5);
    use_ability(&mut g, id, 0, &[]);
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 6);
    settle(&mut g);
    assert!(!g.legal_actions().iter().any(
        |a| matches!(a, Action::Activate{card,..}|Action::AnnounceActivate{card,..} if *card==id)
    ));
    let token = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(token).card, Card::from_catalogue_id(10351));
    assert_eq!(stats(&g, token), (2, 3));
    g.finish_cleanup();
    g.finish_cleanup();
    let cards = g.state.players[Q.index()].library.clone();
    flows::attack(&mut g, token);
    settle(&mut g);
    for &id in cards.iter().rev().take(2) {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[Q.index()].library.len(), cards.len() - 2);
}

#[test]
fn muse_returns_nonlands_then_the_owner_exiles_even_if_the_permanent_was_stolen() {
    let (mut g, id) = walker(MUSE, 5);
    let stolen = put(&mut g, Q, "Goldvein Pick", Zone::Battlefield);
    let secret = put(&mut g, Q, "Shock", Zone::Hand);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    g.record_fixed_control_batch([(g.object_ref(stolen), P)]);
    assert_eq!(g.object_view(stolen).controller, P);
    flows::announce_activation(&mut g, id, 1);
    reject(&mut g, target(land));
    assert!(g.legal_actions().contains(&target(id)));
    aim(&mut g, Target::Card(stolen));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.counter_count(id, CounterKind::Loyalty), 2);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert!(g.observe(P).effect_choice.is_none());
    assert!(!g.observe(P).objects.iter().any(|o| o.id == secret));
    let choice = g.observe(Q).effect_choice.unwrap();
    assert_eq!(choice.candidates.len(), 2);
    assert!(!choice.optional);
    reject(&mut g, Action::DeclineEffectPayment);
    for chosen in [stolen, secret] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::SelectResolutionExile {
                object: g.object_ref(chosen),
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(chosen).zone, Zone::Exile);
        assert_eq!(child.hand_count(Q), 1);
    }
}

#[test]
fn muse_returning_a_token_still_makes_its_owner_exile_a_real_card() {
    let (mut g, id) = walker(MUSE, 5);
    g.create_tokens(Q, Card::from_catalogue_id(10344), 1, false);
    let token = g.controlled_token_ids(Q).next().unwrap();
    let card = put(&mut g, Q, "Forest", Zone::Hand);
    use_ability(&mut g, id, 1, &[Target::Card(token)]);
    passes(&mut g);
    let object = g.object_ref(card);
    assert_eq!(g.observe(Q).effect_choice.unwrap().candidates, [object]);
    assert!(g.observe(P).effect_choice.is_none());
    branch(&mut g, Action::SelectResolutionExile { object });
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.hand_count(Q), 0);
}

#[test]
fn muses_ultimate_casts_zero_to_three_face_up_enemy_spells_in_chosen_order() {
    let (mut g, id) = walker(MUSE, 5);
    let [a, b, c, d, hidden, land] = [
        "Bear Cub",
        "Hill Giant",
        "Grizzly Bears",
        "Bear Cub",
        "Hill Giant",
        "Plains",
    ]
    .map(|name| put(&mut g, Q, name, Zone::Exile));
    g.record_linked_face_down_pile(g.object_ref(hidden), 3, None);
    let own = put(&mut g, P, "Hill Giant", Zone::Exile);
    assert!(!g.legal_actions().iter().any(|a|matches!(a,Action::Activate{card,ability:2,..}|Action::AnnounceActivate{card,ability:2,..} if *card==id)));
    g.add_counter(id, CounterKind::Loyalty, 2);
    g.state.players[P.index()].mana = [0; 6];
    use_ability(&mut g, id, 2, &[]);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    passes(&mut g);
    for card in [hidden, own, land] {
        let forbidden = free(&g, card);
        reject(&mut g, forbidden);
    }
    for (i, card) in [b, a, d].into_iter().enumerate() {
        let mut stop = g.clone();
        branch(&mut stop, Action::FinishResolutionCasts);
        settle(&mut stop);
        assert_eq!(stop.object_view(card).zone, Zone::Exile);
        assert_eq!(
            [b, a, d]
                .into_iter()
                .filter(|&id| stop.on_battlefield(id))
                .count(),
            i
        );
        let offer = free(&g, card);
        branch(&mut g, offer);
        pay(&mut g);
        let spell = g.state.stack.last().unwrap();
        assert_eq!(spell.source.unwrap().id, card);
        assert_eq!(spell.cast.unwrap().payment, [0; 6]);
    }
    let fourth = free(&g, c);
    reject(&mut g, fourth);
    branch(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    for card in [a, b, d] {
        let view = g.object_view(card);
        assert_eq!(
            (view.zone, view.controller, view.owner),
            (Zone::Battlefield, P, Q)
        );
    }
    assert_eq!(g.object_view(c).zone, Zone::Exile);
}
