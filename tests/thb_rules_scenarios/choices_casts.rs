//! Casting and hand choices when a player other than the physical owner acts.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const REVEAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::OpponentExilesNonlandFromTop(6),
            Instruction::OpponentCastsRememberedExileFree,
        ],
    ),
    ..CardRules::EMPTY
};
const CAST_EXILES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastOpponentFaceUpExileFree(3)],
    ),
    ..CardRules::EMPTY
};

fn start(g: &mut Game, p: Player, target: Option<Target>) {
    let spell = put(g, p, "Divination", Zone::Hand);
    cast(g, spell, target);
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn free(g: &Game, card: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

#[test]
fn public_nonland_pick_is_mandatory_before_the_opponent_can_cast_it() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &REVEAL)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Plains", Zone::Library);
    let other = put(&mut g, p, "Shock", Zone::Library);
    let card = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let extra = put(&mut g, p.other(), "Hill Giant", Zone::Exile);
    start(&mut g, p, None);
    assert_eq!(g.actor(), Some(p.other()));
    for viewer in [p, p.other()] {
        let v = g.observe(viewer);
        assert_eq!(v.zone_reveals.len(), 6);
        let pick = v.library_selection.unwrap();
        assert_eq!(pick.remaining.len(), 6);
        assert_eq!(pick.candidates, [g.object_ref(card), g.object_ref(other)]);
        assert_eq!((pick.minimum, pick.maximum), (1, 1));
    }
    reject(&mut g, Action::SelectLibrary { card: land });
    reject(&mut g, Action::FinishLibrarySelection);
    branch(&mut g, Action::SelectLibrary { card });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        branch(&mut g, Action::FinishLibrarySelection);
    }
    assert_eq!(g.actor(), Some(p.other()));
    assert_eq!(g.hand_count(p), 5);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(other))
    );
    let illegal = free(&g, extra);
    reject(&mut g, illegal);
    let mut no = g.clone();
    branch(&mut no, Action::FinishResolutionCasts);
    settle(&mut no);
    assert_eq!(no.object_view(card).zone, Zone::Exile);
    let action = free(&g, card);
    branch(&mut g, action);
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    branch(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    let permanent = g.object_view(card);
    assert_eq!(
        (permanent.zone, permanent.controller, permanent.owner),
        (Zone::Battlefield, p.other(), p)
    );

    let mut lands = scenario(p);
    start(&mut lands, p, None);
    settle(&mut lands);
    assert_eq!(lands.hand_count(p), 6);
    assert_eq!(lands.observe(p.other()).known_hand.len(), 6);
}

#[test]
fn the_three_spell_budget_only_counts_casts_of_face_up_enemy_cards() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CAST_EXILES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let [a, b, c, d, concealed, land] = [
        "Grizzly Bears",
        "Hill Giant",
        "Grizzly Bears",
        "Grizzly Bears",
        "Grizzly Bears",
        "Plains",
    ]
    .map(|name| put(&mut g, p.other(), name, Zone::Exile));
    g.record_linked_face_down_pile(g.object_ref(concealed), 3, None);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Exile);
    start(&mut g, p, None);
    for card in [own, concealed, land] {
        let action = free(&g, card);
        reject(&mut g, action);
    }
    let mut stop = g.clone();
    branch(&mut stop, Action::FinishResolutionCasts);
    settle(&mut stop);
    assert_eq!(stop.object_view(b).zone, Zone::Exile);
    for card in [b, a, d] {
        let action = free(&g, card);
        branch(&mut g, action);
        pay(&mut g);
        assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    }
    let action = free(&g, c);
    reject(&mut g, action);
    branch(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    for card in [a, b, d] {
        let view = g.object_view(card);
        assert_eq!((view.zone, view.controller), (Zone::Battlefield, p));
    }
    assert_eq!(g.object_view(c).zone, Zone::Exile);
}

const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: true,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::ReturnToHandThenOwnerExilesCard],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_stolen_permanent_returns_before_its_owner_privately_chooses() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &BOUNCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let secret = put(&mut g, p.other(), "Shock", Zone::Hand);
    let stolen = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.record_fixed_control_batch([(g.object_ref(stolen), p)]);
    assert_eq!(g.object_view(stolen).controller, p);
    start(&mut g, p, Some(Target::Card(stolen)));
    assert_eq!(g.actor(), Some(p.other()));
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert!(g.observe(p).hand_choice.is_none());
    assert!(!g.observe(p).objects.iter().any(|o| o.id == secret));
    assert_eq!(
        g.observe(p.other()).hand_choice.unwrap().candidates.len(),
        2
    );
    reject(&mut g, Action::ChooseHandCard { object: None });
    for chosen in [secret, stolen] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ChooseHandCard {
                object: Some(g.object_ref(chosen)),
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(chosen).zone, Zone::Exile);
        assert_eq!(child.hand_count(p.other()), 1);
    }
}

const TAKE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[Instruction::GainControlOfTargetPlayersCreatures],
    ),
    ..CardRules::EMPTY
};
#[test]
fn an_indefinite_control_batch_takes_only_creatures_present_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TAKE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let [a, b, land] = ["Grizzly Bears", "Hill Giant", "Forest"]
        .map(|name| put(&mut g, p.other(), name, Zone::Battlefield));
    start(&mut g, p, Some(Target::Player(p.other())));
    settle(&mut g);
    let late = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    for id in [a, b] {
        assert_eq!(g.object_view(id).controller, p);
        assert!(g.state.objects[id as usize].summoning_sick);
    }
    for id in [land, late] {
        assert_eq!(g.object_view(id).controller, p.other());
    }
    g.move_object(a, Zone::Exile);
    g.move_object(a, Zone::Battlefield);
    assert_eq!(g.object_view(a).controller, p.other());
}
