use crate::{
    dgm_text_engine::{change, rules},
    flows,
    forks::branch,
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};
fn replace(g: &mut Game, id: CardId, from: ChoiceColor, to: ChoiceColor) {
    change(g, id);
    branch(g, Action::ReplaceColorWord { from, to });
}

#[test]
fn conditional_protection_uses_changed_words_on_fast_and_layered_boards() {
    let _rules = rules();
    for layered in [false, true] {
        let mut g = scenario(P);
        let familiar = put(&mut g, P, "Mystic Familiar", Battlefield);
        for _ in 0..6 {
            put(&mut g, P, "Forest", Graveyard);
        }
        if layered {
            let bear = put(&mut g, P, "Bear Cub", Battlefield);
            let object = g.object_ref(bear);
            g.remove_abilities_exact(&[object], object, P, AnimationDuration::Permanent);
        }
        assert_eq!(g.keywords(familiar).protection_colors(), 0);
        replace(&mut g, familiar, ChoiceColor::Black, ChoiceColor::Red);
        settle(&mut g);
        assert_eq!(stats(&g, familiar), (2, 3));
        assert_eq!(
            g.keywords(familiar).protection_colors(),
            colors::RED,
            "layered={layered}"
        );
    }
}

#[test]
fn a_generic_basic_land_type_search_has_no_individual_word_to_change() {
    let _rules = rules();
    let mut g = scenario(P);
    let island = put(&mut g, P, "Island", Zone::Library);
    let untyped = put(&mut g, P, "Cavern of Souls", Zone::Library);
    let gardener = put(&mut g, P, "Nervous Gardener", Hand);
    let gardener = announce_hand_disguise(&mut g, gardener).card;
    pay(&mut g);
    settle(&mut g);
    change(&mut g, gardener);
    branch(
        &mut g,
        Action::ReplaceLandWord {
            from: BasicLandType::Island,
            to: BasicLandType::Forest,
        },
    );
    let object = g.object_ref(gardener);
    branch(
        &mut g,
        Action::BeginFaceUp {
            object,
            cost: ManaCost::GREEN,
        },
    );
    choose(&mut g, |a| matches!(a, Action::PayFaceUp { .. }));
    passes(&mut g);
    reject(&mut g, Action::ChooseSearch { card: untyped });
    branch(&mut g, Action::ChooseSearch { card: island });
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(island).zone, Hand);
}

#[test]
fn a_spell_discount_reads_changed_colors_after_life_loss() {
    let _rules = rules();
    let mut g = scenario(P);
    let rowan = put(&mut g, P, "Rowan, Scion of War", Battlefield);
    replace(&mut g, rowan, ChoiceColor::Red, ChoiceColor::Green);
    let red = put(&mut g, P, "Hill Giant", Hand);
    let green = put(&mut g, P, "Grizzly Bears", Hand);
    let damage = put(&mut g, P, "Lava Axe", Hand);
    cast(&mut g, damage, Some(Target::Player(P)));
    settle(&mut g);
    flows::announce_activation(&mut g, rowan, 0);
    crate::pay_if_pending(&mut g);
    settle(&mut g);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: green })
    );
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: red });
}

#[test]
fn a_walkers_changed_dragon_form_applies_to_both_walkers_until_cleanup() {
    let _rules = rules();
    let mut g = scenario(P);
    let sarkhan = put(&mut g, P, "Sarkhan the Masterless", Battlefield);
    let other = put(&mut g, P, "Ajani, Caller of the Pride", Battlefield);
    for walker in [sarkhan, other] {
        g.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    }
    replace(&mut g, sarkhan, ChoiceColor::Red, ChoiceColor::Blue);
    flows::announce_activation(&mut g, sarkhan, 0);
    crate::pay_if_pending(&mut g);
    settle(&mut g);
    for walker in [sarkhan, other] {
        assert_eq!(stats(&g, walker), (4, 4));
        assert_eq!(g.object_view(walker).colors, colors::BLUE);
    }
    g.finish_cleanup();
    assert_eq!(g.object_view(other).colors, colors::WHITE);
}

#[test]
fn the_last_chapters_color_bonus_survives_its_sources_departure() {
    let _rules = rules();
    let mut g = scenario(P);
    let flame = put(&mut g, P, "The Flame of Keld", Battlefield);
    g.set_counters(flame, Counters::of(CounterKind::Lore, 2));
    replace(&mut g, flame, ChoiceColor::Red, ChoiceColor::Black);
    flows::start_step(&mut g, Step::Main1);
    settle(&mut g);
    assert_eq!(g.object_view(flame).zone, Graveyard);
    let target = put(&mut g, Q, "Colossal Dreadmaw", Battlefield);
    let thirst = put(&mut g, P, "Sorin's Thirst", Hand);
    cast(&mut g, thirst, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(g.object_view(target).damage, 4);
}

#[test]
fn sharing_the_sources_actual_color_is_not_a_printed_color_word() {
    let _rules = rules();
    let mut g = scenario(P);
    let walker = put(&mut g, P, "Kasmina, Enigma Sage", Battlefield);
    g.set_counters(walker, Counters::of(CounterKind::Loyalty, 9));
    let blue = put(&mut g, P, "Divination", Zone::Library);
    let red = put(&mut g, P, "Lava Axe", Zone::Library);
    replace(&mut g, walker, ChoiceColor::Blue, ChoiceColor::Red);
    flows::announce_activation(&mut g, walker, 2);
    crate::pay_if_pending(&mut g);
    passes(&mut g);
    assert!(g.observe(Q).search_choice.is_none());
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: blue })
    );
    reject(&mut g, Action::ChooseSearch { card: red });
    branch(&mut g, Action::ChooseSearch { card: blue });
}

fn concealed(g: &mut Game, name: &str) -> ObjectRef {
    let id = put(g, P, name, Zone::Library);
    let entry = g
        .face_down_entry(g.object_ref(id), P, FaceDownCause::Morph, false)
        .unwrap();
    g.stage_entries(vec![entry], None);
    assert!(!g.advance_entries());
    g.object_ref(id)
}

#[test]
fn changing_a_concealed_source_word_updates_the_reveal_cost_without_public_identity() {
    let _rules = rules();
    let mut g = scenario(P);
    let object = concealed(&mut g, "Temur Charger");
    let red = put(&mut g, P, "Lava Axe", Hand);
    let green = put(&mut g, P, "Grizzly Bears", Hand);
    replace(&mut g, object.card, ChoiceColor::Green, ChoiceColor::Red);
    let action = |reveal| Action::TurnFaceUpRevealing { object, reveal };
    let wrong = action(g.object_ref(green));
    let right = action(g.object_ref(red));
    reject(&mut g, wrong);
    branch(&mut g, right);
    assert_eq!(stats(&g, object.card), (3, 1));
}

#[test]
fn a_changed_color_on_an_aura_is_used_to_preview_the_proposed_face_up_creature() {
    let _rules = rules();
    for (name, allowed) in [("Horde Ambusher", true), ("Temur Charger", false)] {
        let mut g = scenario(P);
        let object = concealed(&mut g, name);
        let aura = put(&mut g, Q, "Ray of Frost", Battlefield);
        g.state.objects[aura as usize].attached_to = Some(object);
        replace(&mut g, aura, ChoiceColor::Red, ChoiceColor::Green);
        let reveal = put(
            &mut g,
            P,
            if allowed { "Lava Axe" } else { "Grizzly Bears" },
            Hand,
        );
        let action = Action::TurnFaceUpRevealing {
            object,
            reveal: g.object_ref(reveal),
        };
        if allowed {
            branch(&mut g, action);
        } else {
            reject(&mut g, action);
        }
    }
}

fn switch_land(g: &mut Game, id: CardId, from: BasicLandType, to: BasicLandType) {
    change(g, id);
    branch(g, Action::ReplaceLandWord { from, to });
}

#[test]
fn a_changed_symbol_counter_and_its_tokens_use_the_same_color() {
    let _rules = rules();
    let mut g = scenario(P);
    let namor = put(&mut g, P, "Namor the Sub-Mariner", Battlefield);
    replace(&mut g, namor, ChoiceColor::Blue, ChoiceColor::Red);
    let spell = put(&mut g, P, "Lava Axe", Hand);
    cast(&mut g, spell, Some(Target::Player(Q)));
    settle(&mut g);
    let merfolk = g
        .observe(P)
        .objects
        .into_iter()
        .filter(|o| o.is_token() && o.zone == Battlefield && o.has_subtype("Merfolk"))
        .map(|o| o.colors)
        .collect::<Vec<_>>();
    assert_eq!(merfolk, [colors::RED]);
}

#[test]
fn an_exiled_nursery_protects_islands_and_treefolk_without_protecting_forests() {
    let _rules = rules();
    let mut g = scenario(P);
    let forest = put(&mut g, P, "Forest", Battlefield);
    let island = put(&mut g, P, "Island", Battlefield);
    let treefolk = put(&mut g, P, "Magnigoth Sentry", Battlefield);
    let nursery = put(&mut g, P, "Sapling Nursery", Battlefield);
    switch_land(
        &mut g,
        nursery,
        BasicLandType::Forest,
        BasicLandType::Island,
    );
    branch(&mut g, crate::activation(nursery, 0));
    pay(&mut g);
    assert_eq!(g.object_view(nursery).zone, Zone::Exile);
    settle(&mut g);
    for (id, expected) in [(forest, false), (island, true), (treefolk, true)] {
        assert_eq!(
            g.keywords(id).contains(Keywords::INDESTRUCTIBLE),
            expected,
            "{id}"
        );
    }
}

#[test]
fn an_enchanted_land_uses_the_shrines_current_basic_type_condition() {
    let _rules = rules();
    for (land, before, after) in [("Island", 2, 3), ("Mountain", 3, 2)] {
        let mut g = scenario(P);
        let goblin = put(&mut g, Q, "Goblin Raider", Battlefield);
        let recipient = put(&mut g, Q, land, Battlefield);
        let shrine = put(&mut g, P, "Goblin Shrine", Hand);
        cast(&mut g, shrine, Some(Target::Card(recipient)));
        settle(&mut g);
        assert_eq!(stats(&g, goblin), (before, 2));
        switch_land(
            &mut g,
            shrine,
            BasicLandType::Mountain,
            BasicLandType::Island,
        );
        assert_eq!(stats(&g, goblin), (after, 2));
    }
}

#[test]
fn a_changed_landfall_condition_checks_the_same_type_after_its_source_leaves() {
    let _rules = rules();
    let mut g = scenario(P);
    let canopy = put(&mut g, P, "Roiling Canopy", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let mut lands = vec![];
    for _ in 0..5 {
        lands.push(put(&mut g, P, "Island", Battlefield));
    }
    switch_land(&mut g, canopy, BasicLandType::Forest, BasicLandType::Island);
    let sixth = put(&mut g, P, "Island", Hand);
    branch(&mut g, Action::PlayLand { card: sixth });
    branch(&mut g, crate::target_card(bear));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    g.move_object(canopy, Graveyard);
    let mut short = g.clone();
    short.move_object(lands[0], Graveyard);
    settle(&mut short);
    assert_eq!(stats(&short, bear), (2, 2));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (5, 5));
}

#[test]
fn a_sized_token_keeps_the_departed_sources_changed_color() {
    let _rules = rules();
    let mut g = scenario(P);
    let vessel = put(&mut g, P, "Unwilling Vessel", Battlefield);
    g.add_counter(vessel, CounterKind::Possession, 2);
    replace(&mut g, vessel, ChoiceColor::Blue, ChoiceColor::Red);
    let spell = put(&mut g, P, "Murder", Hand);
    cast(&mut g, spell, Some(Target::Card(vessel)));
    settle(&mut g);
    let spirit = g
        .observe(P)
        .objects
        .into_iter()
        .find(|o| o.is_token() && o.has_subtype("Spirit"))
        .unwrap();
    assert_eq!(
        (spirit.power, spirit.toughness, spirit.colors),
        (2, 2, colors::RED)
    );
}

#[test]
fn a_copy_changes_only_the_colors_described_by_the_exception() {
    let _rules = rules();
    for (name, expected) in [
        ("Grizzly Bears", colors::GREEN | colors::BLUE),
        ("Hill Giant", colors::RED | colors::BLUE),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "The Jolly Balloon Man", Battlefield);
        let creature = put(&mut g, P, name, Battlefield);
        replace(&mut g, source, ChoiceColor::Red, ChoiceColor::Blue);
        branch(&mut g, crate::activation(source, 0));
        branch(&mut g, crate::target_card(creature));
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        crate::pay_if_pending(&mut g);
        settle(&mut g);
        let balloon = g
            .observe(P)
            .objects
            .into_iter()
            .find(|o| o.is_token() && o.has_subtype("Balloon"))
            .unwrap();
        assert_eq!(balloon.colors, expected, "{name}");
    }
}

#[test]
fn a_sacrifice_condition_creates_the_beast_in_the_walkers_changed_color() {
    let _rules = rules();
    let mut g = scenario(P);
    let walker = put(&mut g, P, "Garruk, Veiled Butcher", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let cub = put(&mut g, P, "Bear Cub", Battlefield);
    replace(&mut g, walker, ChoiceColor::Green, ChoiceColor::Blue);
    branch(&mut g, crate::activation(walker, 1));
    crate::pay_if_pending(&mut g);
    passes(&mut g);
    let object = g.object_ref(cub);
    if g.legal_actions().contains(&Action::Sacrifice { object }) {
        branch(&mut g, Action::Sacrifice { object });
    }
    settle(&mut g);
    assert_eq!(g.object_view(cub).zone, Graveyard);
    let beast = g
        .observe(Q)
        .objects
        .into_iter()
        .find(|o| o.is_token() && o.has_subtype("Beast"))
        .unwrap();
    assert_eq!(
        (beast.power, beast.toughness, beast.colors),
        (4, 4, colors::BLUE)
    );
}

#[test]
fn a_token_with_copied_triggers_uses_the_creating_book_for_its_color() {
    let _rules = rules();
    let mut g = scenario(P);
    let book = put(&mut g, P, "The Book of Vile Darkness", Battlefield);
    let eye = put(&mut g, P, "Eye of Vecna", Battlefield);
    let hand = put(&mut g, P, "Hand of Vecna", Battlefield);
    replace(&mut g, book, ChoiceColor::Black, ChoiceColor::White);
    branch(&mut g, crate::activation(book, 0));
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut g, Action::BeginOrderedCosts);
    }
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        let costs = g.observe(P).cast_costs.unwrap();
        let clause = costs
            .clauses
            .iter()
            .position(|row| row.clause == CastCostClause::Additional)
            .unwrap() as u16;
        act(&mut g, Action::ChooseCastCost { clause });
    }
    for id in [eye, hand] {
        let object = g.object_ref(id);
        branch(&mut g, Action::ChooseAdditionalCost { object });
    }
    while g.state.announcing.is_some() {
        choose(&mut g, |action| {
            matches!(
                action,
                Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            )
        });
    }
    settle(&mut g);
    assert_eq!(g.object_view(book).zone, Zone::Exile);
    let token = g
        .observe(Q)
        .objects
        .into_iter()
        .find(|o| o.is_token() && o.name == "Vecna")
        .unwrap();
    assert_eq!(token.colors, colors::WHITE);
}

#[test]
fn a_borrowed_discard_filter_reads_the_donor_instead_of_the_recipient() {
    let _rules = rules();
    for (donor_changed, color) in [(true, false), (false, false), (true, true), (false, true)] {
        let mut g = scenario(P);
        let regulator = put(&mut g, P, "Chandra's Regulator", Battlefield);
        let fence = put(&mut g, P, "Scheming Fence", Hand);
        cast(&mut g, fence, None);
        passes(&mut g);
        let value = EntryChoiceValue::Object(g.object_ref(regulator));
        branch(&mut g, Action::ChooseEntryValue { value });
        settle(&mut g);
        g.state.objects[fence as usize].summoning_sick = false;
        let edited = if donor_changed { regulator } else { fence };
        let (printed, changed) = if color {
            replace(&mut g, edited, ChoiceColor::Red, ChoiceColor::Blue);
            ("Hill Giant", "Divination")
        } else {
            switch_land(
                &mut g,
                edited,
                BasicLandType::Mountain,
                BasicLandType::Island,
            );
            ("Mountain", "Island")
        };
        let source = g.object_ref(fence);
        let slot = g
            .observe(P)
            .inherited_abilities
            .into_iter()
            .find(|row| {
                row.source == source && row.donor == g.object_ref(regulator) && row.ability == 0
            })
            .unwrap()
            .slot;
        let ability = Action::AnnounceInheritedAbility {
            source,
            slot,
            counter_payment: Counters::default(),
        };
        g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        let (wanted, other) = if donor_changed {
            (changed, printed)
        } else {
            (printed, changed)
        };
        let discard = put(&mut g, P, wanted, Hand);
        let object = g.object_ref(discard);
        assert!(g.legal_actions().contains(&ability));
        let keep = put(&mut g, P, other, Hand);
        let invalid = g.object_ref(keep);
        branch(&mut g, ability);
        assert_eq!(g.observe(P).additional_cost.unwrap().candidates, [object]);
        assert!(g.observe(Q).additional_cost.is_none());
        reject(&mut g, Action::ChooseAdditionalCost { object: invalid });
        branch(&mut g, Action::ChooseAdditionalCost { object });
        crate::pay_if_pending(&mut g);
        assert_eq!(g.object_view(discard).zone, Graveyard);
        assert_eq!(g.object_view(keep).zone, Hand);
        assert!(g.object_view(fence).tapped);
        assert!(!g.object_view(regulator).tapped);
        assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    }
}
