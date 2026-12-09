use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const MITE: Card = Card::from_catalogue_id(6677);
const SAMURAI: Card = Card::from_catalogue_id(6676);
const REBEL: Card = Card::from_catalogue_id(6678);
const CAT: Card = Card::from_catalogue_id(5332);

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn tokens(game: &Game, factory: Card) -> Vec<CardId> {
    game.observe(Player::P0)
        .objects
        .iter()
        .filter(|object| object.card == factory && object.zone == Zone::Battlefield)
        .map(|object| object.id)
        .collect()
}

fn announce(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn activation_route(game: &mut Game, player: Player, route: ActivationCostRoute) {
    let index = game
        .observe(player)
        .cost_choices
        .iter()
        .find(|option| option.activation_route == Some(route))
        .expect("affordable Phyrexian route")
        .index;
    act(game, Action::ChooseActivationCost { cost: index });
}

#[test]
fn elesh_norn_doubles_shepherd_and_suppresses_an_opposing_entry_trigger() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let norn = put(
        &mut game,
        player,
        "Elesh Norn, Mother of Machines",
        Zone::Hand,
    );
    let shepherd = put(&mut game, player, "Basilica Shepherd", Zone::Hand);
    for card in [norn, shepherd] {
        cast(&mut game, card, None);
        while matches!(game.state.pending, Pending::Priority)
            && game
                .state
                .stack
                .iter()
                .any(|item| item.kind == StackKind::Spell)
        {
            passes(&mut game);
        }
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        settle(&mut game);
    }
    assert!(game.keywords(norn).contains(Keywords::VIGILANCE));
    assert!(game.keywords(shepherd).contains(Keywords::FLYING));
    assert_eq!(tokens(&game, MITE).len(), 4);

    game.state.active = opponent;
    game.state.priority = opponent;
    let prism = put(&mut game, opponent, "Prophetic Prism", Zone::Hand);
    cast(&mut game, prism, None);
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].cards_drawn_this_turn,
        0
    );
}

#[test]
fn charge_and_attendant_create_exact_mites_after_independent_choices() {
    let player = Player::P0;
    let mut game = scenario(player);
    let charge = put(&mut game, player, "Charge of the Mites", Zone::Hand);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let _ = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let mut damage = game.clone();
    act(&mut damage, Action::AnnounceCast { card: charge });
    act(&mut damage, Action::ChooseMode { mode: 0 });
    target(&mut damage, Target::Card(victim));
    pay(&mut damage);
    settle(&mut damage);
    assert_eq!(damage.object_view(victim).zone, Zone::Graveyard);
    assert!(tokens(&damage, MITE).is_empty());

    act(&mut game, Action::AnnounceCast { card: charge });
    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(tokens(&game, MITE).len(), 2);
    let attendant = put(&mut game, player, "Indoctrination Attendant", Zone::Hand);
    cast(&mut game, attendant, None);
    passes(&mut game);
    passes(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(tokens(&decline, MITE).len(), 2);
    let returned = game.object_ref(ally);
    let source = game.object_ref(attendant);
    reject(&mut game, Action::ChooseEffectObject { object: source });
    act(&mut game, Action::ChooseEffectObject { object: returned });
    assert_eq!(game.object_view(ally).zone, Zone::Hand);
    assert_eq!(game.object_view(attendant).toxic, 1);
    assert_eq!(tokens(&game, MITE).len(), 3);
}

#[test]
fn kemba_rebel_equipment_and_reunited_use_exact_equipped_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hoverwings = put(&mut game, player, "Hexgold Hoverwings", Zone::Hand);
    let bardiche = put(&mut game, player, "Mirran Bardiche", Zone::Hand);
    for card in [hoverwings, bardiche] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(tokens(&game, REBEL).len(), 2);
    let winged = game.object_view(hoverwings).attached_to.unwrap().card;
    let vigilant = game.object_view(bardiche).attached_to.unwrap().card;
    assert_eq!(stats(&game, winged), (3, 2));
    assert_eq!(stats(&game, vigilant), (5, 3));
    assert!(game.keywords(winged).contains(Keywords::FLYING));
    assert!(game.keywords(vigilant).contains(Keywords::VIGILANCE));

    game.state.players[player.index()].mana = [8; 6];
    let kemba = put(&mut game, player, "Kemba, Kha Enduring", Zone::Hand);
    cast(&mut game, kemba, None);
    passes(&mut game);
    target(&mut game, Target::Card(hoverwings));
    settle(&mut game);
    assert_eq!(
        game.object_view(hoverwings).attached_to,
        Some(game.object_ref(kemba))
    );
    assert_eq!(stats(&game, kemba), (4, 3));
    announce(&mut game, kemba, 0);
    pay(&mut game);
    passes(&mut game);
    let cat = tokens(&game, CAT)[0];
    target(&mut game, Target::Card(bardiche));
    settle(&mut game);
    assert_eq!(
        game.object_view(bardiche).attached_to,
        Some(game.object_ref(cat))
    );
    assert_eq!(stats(&game, cat), (6, 4));

    game.state.players[player.index()].mana = [8; 6];
    let protection = put(&mut game, player, "Resistance Reunited", Zone::Hand);
    cast(&mut game, protection, Some(Target::Card(winged)));
    settle(&mut game);
    assert_eq!(stats(&game, winged), (4, 4));
    assert!(!game.keywords(winged).contains(Keywords::INDESTRUCTIBLE));
    assert!(game.keywords(cat).contains(Keywords::INDESTRUCTIBLE));
    game.unattach(game.object_ref(bardiche));
    assert!(game.keywords(cat).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn fleshcutter_attacks_and_overseer_buffs_the_result_only_on_its_turn() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cutter = put(&mut game, player, "Infested Fleshcutter", Zone::Hand);
    let overseer = put(&mut game, player, "Mite Overseer", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for card in [cutter, overseer] {
        cast(&mut game, card, None);
        settle(&mut game);
    }

    for (route, payment, life) in [
        (ActivationCostRoute::Printed, [1, 0, 0, 0, 0, 3], 20),
        (ActivationCostRoute::PhyrexianLife, [0, 0, 0, 0, 0, 3], 18),
    ] {
        let mut paid = game.clone();
        paid.state.players[player.index()].mana = [1, 0, 0, 0, 0, 3];
        announce(&mut paid, overseer, 0);
        activation_route(&mut paid, player, route);
        act(&mut paid, Action::PayCosts { payment });
        assert_eq!(paid.state.players[player.index()].life, life);
        assert!(tokens(&paid, MITE).is_empty());
        settle(&mut paid);
        let mites = tokens(&paid, MITE);
        let [mite] = mites.as_slice() else {
            panic!("Mite Overseer's activation creates one Mite");
        };
        let token = paid.object_view(*mite);
        assert!(token.is_token());
        assert_eq!(token.controller, player);
        assert_eq!(token.kinds, 17);
        assert_eq!(token.colors, 0);
        assert_eq!(token.toxic, 1);
        assert!(token.keywords.contains(Keywords::CANT_BLOCK));
    }

    announce(&mut game, cutter, 0);
    target(&mut game, Target::Card(bear));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, bear), (4, 2));
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    let mite = tokens(&game, MITE)[0];
    assert_eq!(stats(&game, mite), (2, 1));
    assert!(game.keywords(mite).contains(Keywords::FIRST_STRIKE));
    game.state.active = player.other();
    assert_eq!(stats(&game, mite), (1, 1));
    assert!(!game.keywords(mite).contains(Keywords::FIRST_STRIKE));
}

#[test]
fn mondrak_pays_two_other_permanents_and_twilight_spares_only_new_mites() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.create_tokens(player, MITE, 1, false);
    let old = tokens(&game, MITE)[0];
    let mondrak = put(
        &mut game,
        player,
        "Mondrak, Glory Dominus",
        Zone::Battlefield,
    );
    let sacrifice_one = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let sacrifice_two = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    announce(&mut game, mondrak, 0);
    activation_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
    let first = game.object_ref(sacrifice_one);
    let second = game.object_ref(sacrifice_two);
    act(&mut game, Action::ChooseAdditionalCost { object: first });
    reject(&mut game, Action::ChooseAdditionalCost { object: first });
    act(&mut game, Action::ChooseAdditionalCost { object: second });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(mondrak, CounterKind::Indestructible), 1);
    assert_eq!(game.object_view(sacrifice_one).zone, Zone::Graveyard);
    assert_eq!(game.object_view(sacrifice_two).zone, Zone::Graveyard);

    let spell = put(&mut game, player, "White Sun's Twilight", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 5 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_ne!(game.object_view(old).zone, Zone::Battlefield);
    assert_eq!(game.object_view(mondrak).zone, Zone::Battlefield);
    assert_eq!(tokens(&game, MITE).len(), 10);
    assert_eq!(game.state.players[player.index()].life, 23);
}

#[test]
fn wanderer_creates_a_double_striking_samurai_and_picks_each_keeper() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let walker = put(&mut game, player, "The Eternal Wanderer", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 5);
    let mut sweep = game.clone();
    let mut blink = game.clone();
    let stolen = put(&mut blink, opponent, "Bear Cub", Zone::Battlefield);
    let stolen_ref = blink.object_ref(stolen);
    blink.record_control(stolen_ref, player, None);
    announce(&mut blink, walker, 0);
    target(&mut blink, Target::Card(stolen));
    pay(&mut blink);
    settle(&mut blink);
    assert_eq!(blink.object_view(stolen).zone, Zone::Exile);
    blink.begin_step(Step::End);
    blink.prepare_triggers();
    assert!(blink.state.stack.is_empty());
    blink.state.active = opponent;
    blink.state.priority = opponent;
    blink.begin_step(Step::End);
    blink.prepare_triggers();
    settle(&mut blink);
    assert_eq!(blink.object_view(stolen).zone, Zone::Battlefield);
    assert_eq!(blink.object_view(stolen).controller, opponent);

    announce(&mut game, walker, 1);
    pay(&mut game);
    settle(&mut game);
    let samurai = tokens(&game, SAMURAI)[0];
    assert_eq!(stats(&game, samurai), (2, 2));
    assert!(game.keywords(samurai).contains(Keywords::DOUBLE_STRIKE));

    let own = put(&mut sweep, player, "Bear Cub", Zone::Battlefield);
    let own_other = put(&mut sweep, player, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut sweep, opponent, "Bear Cub", Zone::Battlefield);
    let foe_other = put(&mut sweep, opponent, "Hill Giant", Zone::Battlefield);
    announce(&mut sweep, walker, 2);
    pay(&mut sweep);
    passes(&mut sweep);
    let foe_ref = sweep.object_ref(foe);
    let own_ref = sweep.object_ref(own);
    act(&mut sweep, Action::ChooseEffectObject { object: foe_ref });
    act(&mut sweep, Action::ChooseEffectObject { object: own_ref });
    for card in [own, foe] {
        assert_eq!(sweep.object_view(card).zone, Zone::Battlefield);
    }
    for card in [own_other, foe_other] {
        assert_eq!(sweep.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn vindicator_reflects_actual_prevention_and_skrelv_grants_a_chosen_color() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let vindicator = put(&mut game, player, "Phyrexian Vindicator", Zone::Battlefield);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    game.state.priority = opponent;
    cast(&mut game, shock, Some(Target::Card(vindicator)));
    passes(&mut game);
    assert_eq!(game.object_view(vindicator).damage, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(vindicator),
        },
    );
    target(&mut game, Target::Player(opponent));
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);

    let skrelv = put(
        &mut game,
        player,
        "Skrelv, Defector Mite",
        Zone::Battlefield,
    );
    let bearer = put(&mut game, player, "Crawling Chorus", Zone::Battlefield);
    game.state.priority = player;
    announce(&mut game, skrelv, 0);
    let self_target = Action::ChooseTarget {
        target: Target::Card(skrelv),
    };
    if matches!(game.state.pending, Pending::Targets { .. }) {
        reject(&mut game, self_target);
        target(&mut game, Target::Card(bearer));
        activation_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
    } else {
        activation_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
        reject(&mut game, self_target);
        target(&mut game, Target::Card(bearer));
    }
    pay(&mut game);
    passes(&mut game);
    act(
        &mut game,
        Action::ChooseResolutionColor {
            color: ChoiceColor::Red,
        },
    );
    assert_eq!(game.object_view(bearer).toxic, 2);
    assert_eq!(game.state.players[player.index()].life, 18);
    assert!(game.keywords(skrelv).contains(Keywords::CANT_BLOCK));
}
