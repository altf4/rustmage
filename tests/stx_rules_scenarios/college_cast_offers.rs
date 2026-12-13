//! An exact source controls private eligible faces. A chosen exile route owns its replacement.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const LOOK: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::CastLibraryTopUpToSourcePower {
            amount: 7,
            spell_kinds: 4 | 8,
        }],
    }],
    ..CardRules::EMPTY
};
const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileRandomMatchingGraveyardRemember {
                filter: CastFilter::InstantSorcery,
                amount: 1,
            },
            Instruction::GrantRememberedExileCastThenExile,
        ],
    ),
    ..CardRules::EMPTY
};

fn free(g: &Game, card: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face,
    }
}

#[test]
fn own_attack_power_and_departure_lki_bound_the_chosen_spell_face_in_a_private_window() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &LOOK)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.add_counter(giant, CounterKind::PlusOne, 4);
    let far = put(&mut g, p, "Divination", Zone::Library);
    let creature = put(&mut g, p, "Llanowar Elves", Zone::Library);
    let adventure = put(&mut g, p, "Hearth Elemental", Zone::Library);
    let equal = put(&mut g, p, "Abrade", Zone::Library);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::Attack { card: giant });
    act(&mut g, Action::FinishAttackers);
    assert!(
        g.state
            .stack
            .iter()
            .any(|item| matches!(item.kind, StackKind::TriggeredAbility { .. }))
    );
    g.add_counter(source, CounterKind::PlusOne, 1);
    g.move_object(source, Zone::Graveyard);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let looked = g.observe(p).library_cast_look.unwrap();
    assert_eq!(looked.cards.len(), 7);
    let hidden = g.observe(p.other());
    assert!(hidden.library_cast_look.is_none());
    assert!(
        hidden
            .objects
            .iter()
            .all(|o| ![far, creature, adventure, equal].contains(&o.id))
    );
    for (id, face) in [
        (far, CastFace::Normal),
        (creature, CastFace::Normal),
        (adventure, CastFace::Normal),
    ] {
        let unavailable = free(&g, id, face);
        reject(&mut g, unavailable);
    }
    assert!(
        g.legal_actions()
            .contains(&free(&g, equal, CastFace::Normal))
    );
    let cast = free(&g, adventure, CastFace::Adventure);
    let index = g.legal_actions().iter().position(|a| *a == cast).unwrap();
    let root = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, cast);
    assert_eq!(g.snapshot(), indexed.snapshot());
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    let details = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(details.method, CastMethod::Free);
    assert_eq!(details.face, CastFace::Adventure);
    assert_eq!(details.payment, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(adventure).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    indexed.restore(&root).unwrap();
    let mut replay = indexed.clone();
    act(&mut indexed, Action::FinishResolutionCasts);
    act(&mut replay, Action::FinishResolutionCasts);
    assert_eq!(replay.snapshot(), indexed.snapshot());
    assert_eq!(indexed.object_view(adventure).zone, Zone::Library);
    assert!(indexed.observe(p.other()).library_cast_look.is_none());
}
#[test]
fn random_exact_exile_is_paid_and_its_replacement_depends_on_the_selected_route() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &GRANT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let grant = put(&mut g, p, "Opt", Zone::Hand);
    let rock = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let first = put(&mut g, p, "Divination", Zone::Graveyard);
    let second = put(&mut g, p, "Divination", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Divination", Zone::Graveyard);
    cast(&mut g, grant, None);
    let mut replay = g.clone();
    settle(&mut g);
    settle(&mut replay);
    assert_eq!(replay.snapshot(), g.snapshot());
    let rows = g.observe(p).paid_exile_allowances;
    assert_eq!(rows.len(), 1);
    assert!(rows[0].cast_then_exile);
    assert_eq!(rows[0].objects.len(), 1);
    let object = rows[0].objects[0];
    assert!([first, second].contains(&object.card));
    assert_eq!(g.object_view(rock).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
    let action = Action::AnnounceExileAllowance {
        object,
        allowance: rows[0].id,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut g, Action::AnnounceExile { card: object.card });
    let mut broke = g.clone();
    broke.state.players[p.index()].mana = [0; 6];
    reject(&mut broke, action.clone());
    let mut independent = g.clone();
    independent.grant_exile_play_permission(p, object, false);
    act(
        &mut independent,
        Action::AnnounceExile { card: object.card },
    );
    pay(&mut independent);
    assert!(
        !independent
            .state
            .stack
            .last()
            .unwrap()
            .cast
            .unwrap()
            .exile_on_graveyard
    );
    settle(&mut independent);
    assert_eq!(independent.object_view(object.card).zone, Zone::Graveyard);
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(expired.observe(p).paid_exile_allowances.is_empty());
    act(&mut g, action);
    pay(&mut g);
    let cast = g.state.stack.last().unwrap().cast.unwrap();
    assert!(cast.exile_on_graveyard);
    assert_eq!(cast.payment.into_iter().sum::<u32>(), 3);
    settle(&mut g);
    assert_eq!(g.object_view(object.card).zone, Zone::Exile);
    assert_ne!(g.object_ref(object.card), object);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}
