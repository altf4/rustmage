use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const CASTER: Player = Player::P0;
const BASE: Mana = [0, 0, 1, 0, 0, 1];
const BASE_PLUS_BLACK: Mana = [0, 0, 2, 0, 0, 1];
const DOUBLE_BLACK: Mana = [0, 0, 2, 0, 0, 0];

fn setup(target: &str) -> (Game, CardId, CardId) {
    let mut game = scenario(CASTER);
    let feed = put(&mut game, CASTER, "Feed the Cycle", Zone::Graveyard);
    let victim = put(&mut game, CASTER.other(), target, Zone::Battlefield);
    game.grant_graveyard_permission(CASTER, game.object_ref(feed), GraveyardCastKind::Harmonize);
    (game, feed, victim)
}

fn announce(card: CardId) -> Action {
    Action::AnnounceGrantedHarmonize {
        card,
        face: CastFace::Normal,
    }
}

fn both(raw: &mut Game, indexed: &mut Game, action: Action) {
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?} in {:?}", indexed.state.pending));
    indexed
        .apply_index(indexed.actor().unwrap(), indexed.revision(), index)
        .unwrap();
    act(raw, action);
    assert_eq!(raw.snapshot(), indexed.snapshot());
}

fn choose_unpaid_clause(raw: &mut Game, indexed: &mut Game, kind: CastCostClause) {
    let costs = raw
        .state
        .announcing
        .as_ref()
        .unwrap()
        .cast_costs
        .as_ref()
        .unwrap();
    let slot = costs
        .clauses
        .iter()
        .position(|row| row.clause == kind && !row.paid)
        .unwrap();
    both(
        raw,
        indexed,
        Action::ChooseCastCost {
            clause: u16::try_from(slot).unwrap(),
        },
    );
}

fn resolve_feed(
    game: &mut Game,
    feed: CardId,
    victim: CardId,
    helper: Option<CardId>,
    route: ForageRoute,
    foraged: &[CardId],
    pool: Mana,
) {
    game.state.players[CASTER.index()].mana = pool;
    let helper = helper.map(|id| game.object_ref(id));
    let materials: Vec<_> = foraged.iter().map(|id| game.object_ref(*id)).collect();
    let mut indexed = game.clone();
    both(game, &mut indexed, announce(feed));
    for _ in 0..16 {
        if game.state.announcing.is_none() {
            break;
        }
        let action = game
            .legal_actions()
            .into_iter()
            .find(|a| match a {
                Action::ChooseTarget { target } => *target == Target::Card(victim),
                Action::ChooseHarmonizer { object } => *object == helper,
                Action::ChooseForageRoute { route: offered } => *offered == route,
                Action::ChooseForage { object } => materials.contains(object),
                Action::ChooseCastCost { .. } | Action::PayCosts { .. } => true,
                _ => false,
            })
            .unwrap_or_else(|| panic!("missing {route:?} payment in {:?}", game.state.pending));
        both(game, &mut indexed, action);
    }
    assert!(game.state.announcing.is_none());
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method, cast.payment),
        (Zone::Graveyard, CastMethod::GrantedHarmonize, pool)
    );
    assert_eq!(game.state.players[CASTER.index()].mana, [0; 6]);
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    if let Some(helper) = helper {
        assert!(game.object_view(helper.card).tapped);
    }
    for &id in foraged {
        assert_eq!(
            game.object_view(id).zone,
            match route {
                ForageRoute::Food => Zone::Graveyard,
                ForageRoute::ExileThree => Zone::Exile,
                ForageRoute::Black => unreachable!(),
            }
        );
    }
    both(game, &mut indexed, Action::Pass);
    both(game, &mut indexed, Action::Pass);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(feed).zone, Zone::Exile);
}

#[test]
fn feed_pays_additional_black_with_or_without_a_harmonizer() {
    let (mut game, feed, victim) = setup("Hill Giant");
    game.state.players[CASTER.index()].mana = BASE;
    reject(&mut game, announce(feed));
    let mut with_helper = game.clone();
    let helper = put(&mut with_helper, CASTER, "Bear Cub", Zone::Battlefield);
    resolve_feed(
        &mut with_helper,
        feed,
        victim,
        Some(helper),
        ForageRoute::Black,
        &[],
        DOUBLE_BLACK,
    );
    resolve_feed(
        &mut game,
        feed,
        victim,
        None,
        ForageRoute::Black,
        &[],
        BASE_PLUS_BLACK,
    );
}

#[test]
fn granted_harmonize_can_forage_a_noncreature_food_without_tapping_a_creature() {
    let (mut game, feed, victim) = setup("Hill Giant");
    let food = put(&mut game, CASTER, "Candy Trail", Zone::Battlefield);
    resolve_feed(
        &mut game,
        feed,
        victim,
        None,
        ForageRoute::Food,
        &[food],
        BASE,
    );
}

#[test]
fn foraging_from_the_graveyard_requires_three_cards_besides_the_harmonized_spell() {
    let (mut game, feed, victim) = setup("Hill Giant");
    let first = put(&mut game, CASTER, "Forest", Zone::Graveyard);
    let second = put(&mut game, CASTER, "Island", Zone::Graveyard);
    game.state.players[CASTER.index()].mana = BASE;
    reject(&mut game, announce(feed));
    let third = put(&mut game, CASTER, "Swamp", Zone::Graveyard);
    resolve_feed(
        &mut game,
        feed,
        victim,
        None,
        ForageRoute::ExileThree,
        &[first, second, third],
        BASE,
    );
}

#[test]
fn hinatas_target_tax_is_additional_to_both_the_harmonize_and_black_payment() {
    let (mut game, feed, hinata) = setup("Hinata, Dawn-Crowned");
    game.state.players[CASTER.index()].mana = BASE_PLUS_BLACK;
    reject(&mut game, announce(feed));
    resolve_feed(
        &mut game,
        feed,
        hinata,
        None,
        ForageRoute::Black,
        &[],
        [0, 0, 2, 0, 0, 2],
    );
}

#[test]
fn goldhound_can_fund_harmonize_then_be_exiled_as_the_third_forage_card() {
    let p = Player::P1;
    let mut game = scenario(p);
    let feed = put(&mut game, p, "Feed the Cycle", Zone::Graveyard);
    let first = put(&mut game, p, "Forest", Zone::Graveyard);
    let second = put(&mut game, p, "Island", Zone::Graveyard);
    let hound = put(&mut game, p, "Goldhound", Zone::Battlefield);
    let bear = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let battlefield_hound = game.object_ref(hound);
    game.grant_graveyard_permission(p, game.object_ref(feed), GraveyardCastKind::Harmonize);
    game.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];

    let mut tapped = game.clone();
    tapped.state.objects[hound as usize].tapped = true;
    reject(&mut tapped, announce(feed));

    let mut indexed = game.clone();
    both(&mut game, &mut indexed, announce(feed));
    both(
        &mut game,
        &mut indexed,
        Action::ChooseForageRoute {
            route: ForageRoute::ExileThree,
        },
    );
    both(
        &mut game,
        &mut indexed,
        Action::ChooseHarmonizer { object: None },
    );
    both(
        &mut game,
        &mut indexed,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );

    both(
        &mut game,
        &mut indexed,
        Action::ActivateMana {
            card: hound,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 1, 0, 0],
        },
    );
    assert_eq!(game.object_view(hound).zone, Zone::Graveyard);
    let payment = [0, 0, 1, 1, 0, 0];
    assert_eq!(game.state.players[p.index()].mana, payment);
    both(&mut game, &mut indexed, Action::BeginOrderedCosts);
    choose_unpaid_clause(&mut game, &mut indexed, CastCostClause::Additional);
    reject(
        &mut game,
        Action::ChooseForage {
            object: battlefield_hound,
        },
    );
    for id in [first, second, hound] {
        let object = game.object_ref(id);
        both(&mut game, &mut indexed, Action::ChooseForage { object });
    }
    choose_unpaid_clause(&mut game, &mut indexed, CastCostClause::Mana);
    both(&mut game, &mut indexed, Action::PayCosts { payment });
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().id, feed);
    assert_eq!(packet.cast.unwrap().method, CastMethod::GrantedHarmonize);
    assert_eq!(packet.cast.unwrap().payment, payment);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    for id in [first, second, hound] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(bear).zone, Zone::Battlefield);
    both(&mut game, &mut indexed, Action::Pass);
    both(&mut game, &mut indexed, Action::Pass);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(game.object_view(feed).zone, Zone::Exile);
}
