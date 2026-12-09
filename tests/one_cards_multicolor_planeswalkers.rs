use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn walker(game: &mut Game, p: Player, name: &str) -> CardId {
    let card = put(game, p, name, Zone::Hand);
    cast(game, card, None);
    settle(game);
    card
}

fn announce_loyalty(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn choose_target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn finish_loyalty(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<CardId>) {
    act(game, announce_loyalty(card, ability));
    if let Some(target) = target {
        choose_target(game, target);
    }
    finish_loyalty(game);
}

fn cast_compleated(game: &mut Game, p: Player, name: &str, life: u32) -> CardId {
    let source = put(game, p, name, Zone::Hand);
    act(game, Action::AnnounceCast { card: source });
    let route = game
        .observe(p)
        .cost_choices
        .into_iter()
        .find(|route| route.phyrexian_life.unwrap_or(0) == life)
        .unwrap();
    act(game, Action::ChooseSpellCost { cost: route.index });
    if life != 0 {
        act(game, Action::BeginOrderedCosts);
        for clause in [CastCostClause::Life(life), CastCostClause::Mana] {
            let index = game
                .observe(p)
                .cast_costs
                .unwrap()
                .clauses
                .iter()
                .position(|entry| entry.clause == clause && !entry.paid)
                .unwrap() as u16;
            act(game, Action::ChooseCastCost { clause: index });
        }
    }
    pay(game);
    settle(game);
    source
}

#[test]
fn one_multicolor_planeswalkers_kaito_returns_exact_combat_dealer_and_allows_second_use() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = walker(&mut game, p, "Kaito, Dancing Shadow");
    let attacker = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let bystander = put(&mut game, p, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    activate(&mut game, source, 1, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    reject(&mut game, announce_loyalty(source, 2));

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    let returning = Action::ChooseEffectObject {
        object: game.object_ref(attacker),
    };
    for _ in 0..12 {
        if game.legal_actions().contains(&returning) {
            break;
        }
        act(&mut game, Action::Pass);
    }
    let invalid = game.object_ref(bystander);
    reject(&mut game, Action::ChooseEffectObject { object: invalid });
    act(&mut game, returning);
    assert_eq!(game.object_view(attacker).zone, Zone::Hand);
    game.begin_step(Step::Main2);
    game.give_priority();

    let mut locks = game.clone();
    activate(&mut locks, source, 0, Some(enemy));
    settle(&mut locks);
    assert!(!locks.can_block_pair(enemy, bystander));
    assert_eq!(locks.counter_count(source, CounterKind::Loyalty), 4);

    activate(&mut game, source, 2, None);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 1);
    assert!(!game.legal_actions().contains(&announce_loyalty(source, 1)));
    let token = game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token())
        .unwrap();
    assert_eq!(
        (token.power, token.toughness, token.colors, token.kinds & 17),
        (2, 2, 0, 17)
    );
    assert!(token.has_subtype("Drone") && token.keywords.contains(Keywords::DEATHTOUCH));
    game.move_object(token.id, Zone::Exile);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.state.players[p.other().index()].life, 16);
}

#[test]
fn one_multicolor_planeswalkers_kaya_drains_offers_opponent_scry_and_copies_non_aura() {
    let p = Player::P1;
    let mut base = scenario(p);
    let source = walker(&mut base, p, "Kaya, Intangible Slayer");
    let enchantment = put(&mut base, p.other(), "Phyrexian Arena", Zone::Battlefield);
    let creature = put(&mut base, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut base, p, "Witness Protection", Zone::Hand);
    cast(&mut base, aura, Some(Target::Card(creature)));
    settle(&mut base);
    assert!(
        base.object_view(source)
            .keywords
            .contains(Keywords::HEXPROOF)
    );

    let mut drain = base.clone();
    activate(&mut drain, source, 0, None);
    settle(&mut drain);
    assert_eq!(drain.state.players[p.index()].life, 23);
    assert_eq!(drain.state.players[p.other().index()].life, 17);

    let mut draw = base.clone();
    activate(&mut draw, source, 1, None);
    passes(&mut draw);
    assert_eq!(draw.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(draw.actor(), Some(p.other()));
    act(&mut draw, Action::ChooseOptional { accept: true });
    assert!(draw.observe(p).library_choice.is_none());
    assert!(draw.observe(p.other()).library_choice.is_some());
    choose(&mut draw, |a| {
        matches!(
            a,
            Action::ArrangeLibrary {
                destination: LibraryDestination::Bottom,
                ..
            }
        )
    });
    settle(&mut draw);

    for (target, makes_token) in [(enchantment, true), (aura, false)] {
        let mut game = base.clone();
        activate(&mut game, source, 2, Some(target));
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Exile);
        let token = game.observe(p).objects.into_iter().find(|o| o.is_token());
        assert_eq!(token.is_some(), makes_token);
        if let Some(token) = token {
            assert_eq!(
                (
                    token.name,
                    token.power,
                    token.toughness,
                    token.colors,
                    token.kinds & 33
                ),
                ("Phyrexian Arena", 1, 1, 1, 33)
            );
            assert!(token.has_subtype("Spirit") && token.keywords.contains(Keywords::FLYING));
        }
    }
}

#[test]
fn one_multicolor_planeswalkers_lukka_paid_routes_restricted_mana_token_and_fixed_damage() {
    let p = Player::P1;
    for life in [0, 2] {
        let mut game = scenario(p);
        let source = cast_compleated(&mut game, p, "Lukka, Bound to Ruin", life);
        assert_eq!(
            game.counter_count(source, CounterKind::Loyalty),
            5 - u64::from(life)
        );
        let big = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let foe = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let another = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        let hand_creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        let noncreature = put(&mut game, p, "Shock", Zone::Hand);
        if life == 0 {
            let mut divided = game.clone();
            act(&mut divided, announce_loyalty(source, 2));
            for id in [foe, another] {
                choose_target(&mut divided, id);
            }
            act(&mut divided, Action::FinishTargets);
            act(&mut divided, Action::AllocateTargetAmount { amount: 2 });
            act(&mut divided, Action::AllocateTargetAmount { amount: 1 });
            pay(&mut divided);
            divided.move_object(big, Zone::Exile);
            settle(&mut divided);
            assert_eq!(divided.object_view(foe).zone, Zone::Graveyard);
            assert_eq!(divided.object_view(another).damage, 1);
        } else {
            reject(&mut game, announce_loyalty(source, 2));
        }
        let mut mana = game.clone();
        mana.state.players[p.index()].mana = [0; 6];
        activate(&mut mana, source, 0, None);
        settle(&mut mana);
        reject(&mut mana, Action::AnnounceCast { card: noncreature });
        cast(&mut mana, hand_creature, None);
        settle(&mut mana);
        assert_eq!(mana.object_view(hand_creature).zone, Zone::Battlefield);

        activate(&mut game, source, 1, None);
        settle(&mut game);
        let token = game
            .observe(p)
            .objects
            .into_iter()
            .find(|o| o.is_token())
            .unwrap();
        assert_eq!(
            (token.power, token.toughness, token.colors, token.toxic),
            (3, 3, 16, 1)
        );
    }
}

#[test]
fn one_multicolor_planeswalkers_nahiri_attacks_loots_and_exiles_exact_hasty_copy() {
    let p = Player::P0;
    let mut base = scenario(p);
    let source = cast_compleated(&mut base, p, "Nahiri, the Unforgiving", 2);
    assert_eq!(base.counter_count(source, CounterKind::Loyalty), 3);
    let attacker = put(&mut base, p.other(), "Grizzly Bears", Zone::Battlefield);
    let too_costly = put(&mut base, p, "Hill Giant", Zone::Graveyard);
    let hand = put(&mut base, p, "Island", Zone::Hand);
    let creature = put(&mut base, p, "Grizzly Bears", Zone::Graveyard);
    let equipment = put(&mut base, p, "Short Bow", Zone::Graveyard);

    let mut attacks = base.clone();
    activate(&mut attacks, source, 0, Some(attacker));
    settle(&mut attacks);
    let row = attacks.observe(p).source_linked_effects.unwrap()[0];
    assert_eq!(row.recipient, attacks.object_ref(attacker));
    assert_eq!(row.kind, SourceLinkedEffectKind::AttackPlayerUntilNextTurn);

    let mut loots = base.clone();
    activate(&mut loots, source, 1, None);
    passes(&mut loots);
    assert_eq!(loots.state.players[p.index()].cards_drawn_this_turn, 0);
    act(&mut loots, Action::Discard { card: hand });
    settle(&mut loots);
    assert_eq!(loots.object_view(hand).zone, Zone::Graveyard);
    assert_eq!(loots.state.players[p.index()].cards_drawn_this_turn, 1);

    for target in [creature, equipment] {
        let mut copies = base.clone();
        act(&mut copies, announce_loyalty(source, 2));
        reject(
            &mut copies,
            Action::ChooseTarget {
                target: Target::Card(too_costly),
            },
        );
        choose_target(&mut copies, target);
        finish_loyalty(&mut copies);
        settle(&mut copies);
        let token = copies
            .observe(p)
            .objects
            .into_iter()
            .find(|o| o.is_token())
            .unwrap();
        assert_eq!(token.card, copies.object_view(target).card);
        assert!(token.keywords.contains(Keywords::HASTE));
        assert_eq!(copies.object_view(target).zone, Zone::Exile);
        copies.begin_step(Step::End);
        copies.prepare_triggers();
        settle(&mut copies);
        assert_ne!(copies.object_view(token.id).zone, Zone::Battlefield);
    }
}
