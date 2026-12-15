use super::companions::*;
use super::*;

#[test]
fn gyruda_selects_exactly_one_even_creature_across_both_new_mill_batches() {
    let mut g = scenario(P);
    let gyruda = put(&mut g, P, GYRUDA, Zone::Hand);
    let old = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let own = put(&mut g, P, "Fiend Artisan", Zone::Library);
    let odd = put(&mut g, Q, "Aegis Turtle", Zone::Library);
    let other = put(&mut g, Q, "Hill Giant", Zone::Library);
    let spell = put(&mut g, P, "Heartless Act", Zone::Library);
    let counts = g.state.players.each_ref().map(|p| p.library.len());
    cast_hybrid(&mut g, gyruda, [0, 1, 1, 0, 0, 0], 4);
    resolve(&mut g);
    resolve(&mut g);
    assert_eq!(
        g.state.players.each_ref().map(|p| p.library.len()),
        counts.map(|n| n - 4)
    );
    let selection = |state: &Game, id| Action::SelectMilled {
        object: state.object_ref(id),
    };
    let [stale, low, wrong, mine, theirs] =
        [old, odd, spell, own, other].map(|id| selection(&g, id));
    for invalid in [stale, low, wrong, Action::FinishMilledSelection] {
        reject(&mut g, invalid);
    }
    assert!(g.legal_actions().contains(&mine));
    branch(&mut g, theirs);
    settle(&mut g);
    let view = g.object_view(other);
    assert_eq!(
        (view.zone, view.controller, view.owner),
        (Zone::Battlefield, P, Q)
    );
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
}

#[test]
fn jegantha_produces_all_five_colors_together_without_funding_generic_costs() {
    let mut g = scenario(P);
    let elk = put(&mut g, P, JEGANTHA, Zone::Hand);
    cast_hybrid(&mut g, elk, [0, 0, 0, 1, 0, 0], 4);
    settle(&mut g);
    let tap = Action::ActivateMana {
        card: elk,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production: [1, 1, 1, 1, 1, 0],
    };
    reject(&mut g, tap.clone());
    g.state.objects[elk as usize].summoning_sick = false;
    let rock = put(&mut g, P, "Indatha Crystal", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: rock });
    branch(&mut g, tap);
    assert_eq!(g.state.players[0].mana, [1, 1, 1, 1, 1, 0]);
    assert!(g.object_view(elk).tapped);
    g.move_object(elk, Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: rock });
    let bear = put(&mut g, P, "Bear Cub", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: bear });
    let turtle = put(&mut g, P, "Aegis Turtle", Zone::Hand);
    cast(&mut g, turtle, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [1, 0, 1, 1, 1, 0]);
}

#[test]
fn kaheera_grants_the_union_once_per_other_creature_even_with_two_matching_subtypes() {
    let mut g = scenario(P);
    let lord = put(&mut g, P, KAHEERA, Zone::Hand);
    let other = put(&mut g, Q, "Fiend Artisan", Zone::Battlefield);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let recipients = [
        "Savannah Lions",
        JEGANTHA,
        "Fiend Artisan",
        "Colossal Dreadmaw",
        KERUGA,
        "Barkform Harvester",
    ]
    .map(|name| put(&mut g, P, name, Zone::Battlefield));
    g.create_sized_token(P, Card::from_catalogue_id(10089), 3);
    let both = g.controlled_token_ids(P).next().unwrap();
    let original = recipients.map(|id| stats(&g, id));
    cast_hybrid(&mut g, lord, [1, 0, 0, 0, 1, 0], 1);
    settle(&mut g);
    assert_eq!(stats(&g, lord), (3, 2));
    assert!(g.keywords(lord).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, bear), (2, 2));
    assert_eq!(stats(&g, other), (1, 1));
    for (id, (power, toughness)) in recipients.into_iter().zip(original) {
        assert_eq!(
            stats(&g, id),
            (power + 1, toughness + 1),
            "{:?}",
            g.object_view(id).card
        );
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    }
    assert_eq!(stats(&g, both), (4, 4));
    assert!(g.keywords(both).contains(Keywords::VIGILANCE));
    g.move_object(lord, Zone::Hand);
    assert_eq!(stats(&g, both), (3, 3));
    assert!(!g.keywords(both).contains(Keywords::VIGILANCE));
}

#[test]
fn keruga_counts_live_other_permanents_including_noncreatures() {
    let mut g = scenario(P);
    let source = put(&mut g, P, KERUGA, Zone::Hand);
    put(&mut g, P, "Indatha Crystal", Zone::Battlefield);
    let leaving = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    put(&mut g, P, "Bear Cub", Zone::Battlefield);
    cast_hybrid(&mut g, source, [0, 1, 0, 0, 1, 0], 3);
    resolve(&mut g);
    let mut live = g.clone();
    settle(&mut live);
    assert_eq!(live.state.players[0].cards_drawn_this_turn, 2);
    g.move_object(leaving, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn lurrus_permission_is_for_one_low_value_permanent_on_the_controllers_turn() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, LURRUS, Zone::Battlefield);
    let source = g.object_ref(cat);
    let turtle = put(&mut g, P, "Aegis Turtle", Zone::Graveyard);
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let replay = |card| Action::AnnounceSourceGraveyard {
        card,
        source,
        play_kind: SourcePlayKind::FilteredGraveyardPlay,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    for (name, owner) in [
        ("Hill Giant", P),
        ("Shock", P),
        ("Forest", P),
        ("Bear Cub", Q),
    ] {
        let invalid = put(&mut g, owner, name, Zone::Graveyard);
        reject(&mut g, replay(invalid));
    }
    let flash = put(&mut g, P, "Spectral Sailor", Zone::Graveyard);
    let mut off = g.clone();
    off.state.active = Q;
    reject(&mut off, replay(flash));
    g.state.players[0].mana = [0, 1, 0, 0, 1, 1];
    branch(&mut g, replay(bear));
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    assert_eq!(g.state.players[0].mana, [0, 1, 0, 0, 0, 0]);
    reject(&mut g, replay(turtle));
    g.move_object(cat, Zone::Exile);
    g.move_object(cat, Zone::Battlefield);
    reject(&mut g, replay(turtle));
    assert!(g.keywords(cat).contains(Keywords::LIFELINK));
}

#[test]
fn lutri_can_redirect_a_copy_of_its_controllers_spell_only_on_a_cast_entry() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Shock", Zone::Hand);
    let own = put(&mut g, P, "Shock", Zone::Hand);
    let otter = put(&mut g, P, LUTRI, Zone::Hand);
    cast(&mut g, own, Some(Target::Player(Q)));
    act(&mut g, Action::Pass);
    cast(&mut g, enemy, Some(Target::Player(P)));
    act(&mut g, Action::Pass);

    let mut blink = g.clone();
    let other = put(&mut blink, P, LUTRI, Zone::Battlefield);
    let spell = put(&mut blink, P, "Planar Incision", Zone::Hand);
    cast(&mut blink, spell, Some(Target::Card(other)));
    resolve(&mut blink);
    assert_eq!(blink.state.stack.len(), 2);
    settle(&mut blink);
    assert_eq!(blink.state.players[1].life, 18);

    cast_hybrid(&mut g, otter, [0, 1, 0, 1, 0, 0], 1);
    resolve(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(enemy),
        },
    );
    iko::aim(&mut g, Target::Spell(own));
    resolve(&mut g);
    let mut keep = g.clone();
    act(&mut keep, Action::FinishStackTargets);
    settle(&mut keep);
    assert_eq!(keep.state.players[1].life, 16);

    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(bear),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn obosh_uses_the_announced_x_and_recognizes_a_sacrificed_artifacts_damage() {
    let mut g = scenario(P);
    put(&mut g, P, OBOSH, Zone::Battlefield);
    let dino = put(&mut g, Q, "Gigantosaurus", Zone::Battlefield);
    for (x, damage) in [(2, 2), (3, 6)] {
        let mut child = g.clone();
        let geyser = put(&mut child, P, "Volcanic Geyser", Zone::Hand);
        act(&mut child, Action::AnnounceCast { card: geyser });
        act(&mut child, Action::ChooseX { value: x });
        iko::aim(&mut child, Target::Card(dino));
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.object_view(dino).damage, damage);
    }
    let trap = put(&mut g, P, "Springjaw Trap", Zone::Battlefield);
    act(&mut g, activate(trap, 0));
    iko::aim(&mut g, Target::Player(Q));
    pay(&mut g);
    assert_eq!(g.object_view(trap).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 14);
    let shot = put(&mut g, Q, "Shock", Zone::Hand);
    if g.actor() == Some(P) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, shot, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
}

#[test]
fn umori_chooses_a_public_type_on_entry_and_discounts_a_multitype_spell_only_once() {
    let mut g = scenario(P);
    let ooze = put(&mut g, P, UMORI, Zone::Hand);
    let giant = put(&mut g, P, "Crystalline Giant", Zone::Hand);
    let rock = put(&mut g, P, "Indatha Crystal", Zone::Hand);
    cast_hybrid(&mut g, ooze, [0, 0, 1, 0, 1, 0], 2);
    resolve(&mut g);
    let artifact = CardTypeChoice::Noncreature(NoncreatureCardType::Artifact);
    for choice in [CardTypeChoice::Creature, artifact] {
        let mut child = g.clone();
        let value = EntryChoiceValue::AnyCardType(choice);
        branch(&mut child, Action::ChooseEntryValue { value });
        assert_eq!(
            child
                .observe(Q)
                .objects
                .into_iter()
                .find(|o| o.id == ooze)
                .unwrap()
                .entry_choice,
            Some(value)
        );
        child.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut child, Action::AnnounceCast { card: giant });
        child.state.players[0].mana[5] = 2;
        assert_eq!(
            child
                .legal_actions()
                .contains(&Action::AnnounceCast { card: rock }),
            choice == artifact
        );
        cast(&mut child, giant, None);
        assert_eq!(child.state.players[0].mana, [0; 6]);
        settle(&mut child);
        assert!(child.on_battlefield(giant));
    }
}

#[test]
fn zirda_reduction_leaves_one_for_cycling_and_its_own_tap_action() {
    let mut g = scenario(P);
    let fox = put(&mut g, P, ZIRDA, Zone::Battlefield);
    let land = put(&mut g, P, "Ketria Triome", Zone::Hand);
    let rock = put(&mut g, P, "Ketria Crystal", Zone::Hand);
    let bear = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    for (card, ability) in [(land, 0), (rock, 1), (fox, 0)] {
        g.state.players[0].mana = [0; 6];
        reject(&mut g, activate(card, ability));
        g.state.players[0].mana[5] = 1;
        act(&mut g, activate(card, ability));
        if card == fox {
            iko::aim(&mut g, Target::Card(bear));
        }
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    assert!(g.object_view(fox).tapped);
    // This is a turn restriction on blocking, independent of the creature's abilities.
    assert!(!g.can_be_blocker(bear));
    g.remove_abilities_exact(
        &[g.object_ref(bear)],
        g.object_ref(fox),
        P,
        AnimationDuration::EndOfTurn,
    );
    g.move_object(fox, Zone::Graveyard);
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let mut combat = g.clone();
    attack(&mut combat, attacker);
    reject(
        &mut combat,
        Action::Block {
            attacker,
            blocker: bear,
        },
    );
    g.finish_cleanup();
    g.state.active = P;
    assert!(g.can_be_blocker(bear));
}

#[test]
fn yorion_can_decline_or_exile_a_merge_and_returns_each_surviving_component_separately() {
    let mut g = scenario(P);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    let borrowed = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    g.record_control(g.object_ref(borrowed), P, None);
    let gone = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let host = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let part = put(&mut g, P, "Parcelbeast", Zone::Hand);
    g.create_tokens(P, Card::from_catalogue_id(5241), 1, false);
    let token = g.controlled_token_ids(P).next().unwrap();
    act(
        &mut g,
        Action::AnnounceMutate {
            card: part,
            face: CastFace::Normal,
            cost: ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 1, 0],
            },
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    iko::aim(&mut g, Target::Card(host));
    pay(&mut g);
    resolve(&mut g);
    act(&mut g, Action::ChooseMutationPlacement { on_top: false });
    settle(&mut g);
    let bird = put(&mut g, P, YORION, Zone::Hand);
    cast_hybrid(&mut g, bird, [1, 1, 0, 0, 0, 0], 3);
    resolve(&mut g);
    resolve(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishEffectChoice);
    settle(&mut decline);
    assert_eq!(decline.mutation_count(decline.object_ref(host)), 1);
    let select = |id| Action::ChooseEffectObject {
        object: decline.object_ref(id),
    };
    for id in [land, borrowed, bird] {
        reject(&mut g, select(id));
    }
    for id in [host, token, gone] {
        act(&mut g, select(id));
    }
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        branch(&mut g, Action::FinishEffectChoice);
    }
    let order = g.observe(P).merge_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Exile);
    assert!(g.observe(Q).merge_ordering_choice.is_none());
    let first = *order.components.iter().find(|o| o.card == part).unwrap();
    branch(&mut g, Action::ChooseMergeOrder { first });
    settle(&mut g);
    for id in [host, part, gone] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    g.move_object(gone, Zone::Graveyard);
    g.move_object(gone, Zone::Exile);
    g.move_object(bird, Zone::Graveyard);
    g.begin_step(Step::End);
    g.prepare_triggers();
    settle(&mut g);
    assert!(g.on_battlefield(host) && g.on_battlefield(part));
    assert_eq!(stats(&g, host), (2, 2));
    assert_eq!(stats(&g, part), (2, 4));
    assert_eq!(g.mutation_count(g.object_ref(host)), 0);
    assert_eq!(g.object_view(gone).zone, Zone::Exile);
    assert_eq!(g.controlled_token_ids(P).count(), 0);
}
