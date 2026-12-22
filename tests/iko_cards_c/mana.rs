use super::*;

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn naturalist_pays_for_creatures_and_mutation_but_only_kinnans_bonus_is_unrestricted() {
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Humble Naturalist", Zone::Battlefield);
    let spell = put(&mut g, p, "Unsummon", Zone::Hand);
    let sailor = put(&mut g, p, "Spectral Sailor", Zone::Hand);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Parcelbeast", Zone::Hand);
    put(
        &mut g,
        p.other(),
        "Kinnan, Bonder Prodigy",
        Zone::Battlefield,
    );
    for color in 0..5 {
        let mut mana = [0; 6];
        mana[color] = 1;
        let mut paid = g.clone();
        branch(&mut paid, tap(source, mana));
        assert_eq!(paid.state.players[p.index()].mana, mana);
        assert_eq!(paid.available_mana(p, mana_lots::Purpose::Other), [0; 6]);
        assert!(paid.state.stack.is_empty());
    }
    reject(&mut g, tap(source, COLORLESS));
    reject(&mut g, Action::AnnounceCast { card: spell });
    let mut mutate_only = g.clone();
    mutate_only.state.players[p.index()].mana = GREEN;
    act(&mut mutate_only, tap(source, BLUE));
    mutate(&mut mutate_only, part, body, 0, [0, 1, 0, 0, 1, 0], true);
    settle(&mut mutate_only);
    assert_eq!(mutate_only.state.players[p.index()].mana, [0; 6]);
    let mut ability = g.clone();
    let oasis = put(&mut ability, p, "Death's Oasis", Zone::Battlefield);
    reject(&mut ability, activation(oasis, 0));
    act(&mut ability, tap(source, GREEN));
    reject(&mut ability, activation(oasis, 0));
    let kinnan = put(&mut g, p, "Kinnan, Bonder Prodigy", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    aim(&mut g, Target::Card(kinnan));
    act(&mut g, tap(source, BLUE));
    assert_eq!(g.state.players[p.index()].mana, [0, 2, 0, 0, 0, 0]);
    assert_eq!(g.available_mana(p, mana_lots::Purpose::Other), BLUE);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, BLUE);
    assert_eq!(g.available_mana(p, mana_lots::Purpose::Other), [0; 6]);
    cast(&mut g, sailor, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.on_battlefield(sailor));
}

#[test]
fn prophet_chooses_between_mana_and_a_stack_based_mill_and_kinnan_ignores_lands() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let source = put(&mut g, p, "Skull Prophet", Zone::Battlefield);
    let mut sick = g.clone();
    sick.state.objects[source as usize].summoning_sick = true;
    reject(&mut sick, tap(source, BLACK));
    reject(&mut sick, activation(source, 1));
    reject(&mut g, tap(source, BLUE));
    for color in [GREEN, BLACK] {
        let mut single = g.clone();
        act(&mut single, tap(source, color));
        assert_eq!(single.state.players[p.index()].mana, color);
        reject(&mut single, activation(source, 1));
    }
    put(&mut g, p, "Kinnan, Bonder Prodigy", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let rock = put(&mut g, p, "Hedron Archive", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: land });
    act(&mut g, tap(rock, [0, 0, 0, 0, 0, 2]));
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 1, 3]);
    let mut doubled = g.clone();
    act(&mut doubled, tap(source, BLACK));
    assert_eq!(doubled.state.players[p.index()].mana, [0, 0, 2, 0, 1, 3]);
    let top = put(&mut g, p, "Island", Zone::Library);
    let next = put(&mut g, p, "Bear Cub", Zone::Library);
    act(&mut g, activation(source, 1));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.object_view(source).tapped);
    reject(&mut g, tap(source, GREEN));
    assert_eq!(g.top_library_card(p), Some(next));
    settle(&mut g);
    for id in [top, next] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[p.index()].library.len(), 8);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 1, 3]);
}

#[test]
fn kinnan_private_look_excludes_changelings_and_randomizes_only_the_remainder() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Kinnan, Bonder Prodigy", Zone::Battlefield);
    let deeper = put(&mut g, p, "Bear Cub", Zone::Library);
    let cards = [
        "Forest",
        "Novice Inspector",
        "Three Tree Mascot",
        "Shock",
        "Honey Mammoth",
    ]
    .map(|name| put(&mut g, p, name, Zone::Library));
    g.state.players[p.index()].mana = [0, 1, 0, 0, 1, 4];
    reject(&mut g, activation(source, 0));
    g.state.players[p.index()].mana[5] = 5;
    act(&mut g, activation(source, 0));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    resolve(&mut g);
    assert!(g.observe(p.other()).library_selection.is_none());
    assert_eq!(g.observe(p).library_selection.unwrap().remaining.len(), 5);
    for card in [deeper, cards[0], cards[1], cards[2], cards[3]] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    for accept in [false, true] {
        let mut child = g.clone();
        if accept {
            act(&mut child, Action::SelectLibrary { card: cards[4] });
        }
        let before = child.state.rng;
        branch(&mut child, Action::FinishLibrarySelection);
        settle(&mut child);
        assert_ne!(child.state.rng, before);
        assert_eq!(child.on_battlefield(cards[4]), accept);
        assert_eq!(
            child.state.players[p.index()].life_gained_this_turn,
            if accept { 4 } else { 0 }
        );
        assert_eq!(child.top_library_card(p), Some(deeper));
        assert_eq!(child.hand_count(p), 0);
    }
}

fn nest(card: CardId) -> Action {
    Action::AnnounceMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        production: COLORLESS,
    }
}

fn exile_for_mana(g: &mut Game, source: CardId, fuel: CardId) {
    act(g, nest(source));
    let object = g.object_ref(fuel);
    branch(g, Action::ChooseAdditionalCost { object });
    pay(g);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(fuel).zone, Zone::Exile);
    assert!(!g.object_view(source).tapped);
}

#[test]
fn nest_surveils_only_on_its_own_upkeep_and_can_use_the_milled_card_to_pay_for_a_spell() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Titans' Nest", Zone::Battlefield);
    put(&mut g, p, "Kinnan, Bonder Prodigy", Zone::Battlefield);
    let first = put(&mut g, p, "Island", Zone::Library);
    let foreign = put(&mut g, p.other(), "Island", Zone::Graveyard);
    let mut away = g.clone();
    away.state.active = p.other();
    step(&mut away, Step::Upkeep);
    assert!(away.state.stack.is_empty());
    step(&mut g, Step::Upkeep);
    resolve(&mut g);
    let mut keep = g.clone();
    act(
        &mut keep,
        Action::ArrangeLibrary {
            card: first,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut keep);
    assert_eq!(keep.top_library_card(p), Some(first));
    reject(&mut keep, nest(source));
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: first,
            destination: LibraryDestination::Graveyard,
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = BLUE;
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: draw });
    let second = put(&mut g, p, "Forest", Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: draw });
    exile_for_mana(&mut g, source, first);
    let mut illegal = g.clone();
    act(&mut illegal, nest(source));
    for card in [first, foreign] {
        let object = illegal.object_ref(card);
        reject(&mut illegal, Action::ChooseAdditionalCost { object });
    }
    exile_for_mana(&mut g, source, second);
    assert_eq!(g.state.players[p.index()].mana, [0, 1, 0, 0, 0, 2]);
    assert_eq!(g.available_mana(p, mana_lots::Purpose::Other), BLUE);
    act(&mut g, Action::AnnounceCast { card: draw });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn nest_rejects_artifacts_without_color_activated_abilities_and_x_spell_payments() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Titans' Nest", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
    for _ in 0..2 {
        let fuel = put(&mut g, p, "Forest", Zone::Graveyard);
        exile_for_mana(&mut g, source, fuel);
    }
    let plain = put(&mut g, p, "Barkform Harvester", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: plain });
    let sailor = put(&mut g, p, "Spectral Sailor", Zone::Battlefield);
    reject(&mut g, activation(sailor, 0));
    let scalable = put(&mut g, p, "Wildwood Scourge", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: scalable });
    reject(&mut g, Action::ChooseX { value: 2 });
    act(&mut g, Action::ChooseX { value: 1 });
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 2]);
    settle(&mut g);
    assert_eq!(stats(&g, scalable), (1, 1));
}
