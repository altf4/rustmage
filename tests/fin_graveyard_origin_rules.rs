//! Shared battlefield permission to cast matching cards from one's graveyard.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const PAID_ORIGIN: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CastFromGraveyardWithLife {
        filter: CastFilter::Artifact,
        life: 3,
        entry_counter: CounterKind::Finality,
    }],
}];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: PAID_ORIGIN,
    extras: &CardExtras {
        static_ability_groups: PAID_ORIGIN,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn route(g: &Game, card: CardId) -> Action {
    Action::AnnounceGraveyardWithLife {
        object: g.object_ref(card),
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
        life: 3,
        entry_counter: Some(CounterKind::Finality),
    }
}

fn choose_cost(g: &mut Game, kind: CastCostClause) {
    let clause = g
        .observe(g.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == kind && !row.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

#[test]
fn paid_origin_checks_timing_ownership_and_joint_life_and_mana_funding() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Clamorous Ironclad", Zone::Graveyard);
    let other_artifact = put(&mut g, p.other(), "Clamorous Ironclad", Zone::Graveyard);
    let nonartifact = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let hidden = put(&mut g, p, "Clamorous Ironclad", Zone::Hand);
    let action = route(&g, artifact);
    reject(&mut g, action.clone());

    g.state.objects[provider as usize].controller = p;
    for id in [other_artifact, nonartifact, hidden] {
        let forbidden = route(&g, id);
        reject(&mut g, forbidden);
    }
    let view = g.observe(p.other());
    assert!(
        view.objects
            .iter()
            .any(|o| o.id == artifact && o.zone == Zone::Graveyard)
    );
    assert!(!view.objects.iter().any(|o| o.id == hidden));
    assert!(!view.actions.contains(&action));

    g.state.step = Step::BeginCombat;
    reject(&mut g, action.clone());
    g.state.step = Step::Main1;
    g.state.players[p.index()].life = 2;
    reject(&mut g, action.clone());
    g.state.players[p.index()].life = 3;
    assert!(g.legal_actions().contains(&action));
    g.state.players[p.index()].life = 4;
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, action.clone());

    for _ in 0..3 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    put(&mut g, p, "Mountain", Zone::Battlefield);
    act(&mut g, action);
    for _ in 0..4 {
        choose(&mut g, |a| matches!(a, Action::TapMana { .. }));
    }
    act(&mut g, Action::BeginOrderedCosts);
    choose_cost(&mut g, CastCostClause::Life(3));
    assert_eq!(g.state.players[p.index()].life, 1);
    choose_cost(&mut g, CastCostClause::Mana);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(g.counter_amounts(artifact).get(CounterKind::Finality), 1);
    g.move_object(artifact, Zone::Graveyard);
    assert_eq!(g.object_view(artifact).zone, Zone::Exile);
}

#[test]
fn paid_origin_receipt_survives_provider_departure_and_owned_branch_restore() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Interface Ace", Zone::Graveyard);
    let normal = Action::AnnounceCast { card: artifact };
    g.grant_graveyard_permission(p, g.object_ref(artifact), GraveyardCastKind::Cast);

    let action = route(&g, artifact);
    let origin = g.snapshot();
    let revision = g.revision();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut raw = g.clone();
    let mut indexed = g.clone();
    act(&mut raw, action.clone());
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    for branch in [&mut raw, &mut indexed] {
        pay(branch);
        choose_cost(branch, CastCostClause::Life(3));
        branch.move_object(provider, Zone::Graveyard);
        settle(branch);
        assert_eq!(
            branch.counter_amounts(artifact).get(CounterKind::Finality),
            1
        );
        assert_eq!(branch.state.players[p.index()].life, 17);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&origin).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );

    act(&mut indexed, normal);
    pay(&mut indexed);
    settle(&mut indexed);
    assert_eq!(
        indexed.counter_amounts(artifact).get(CounterKind::Finality),
        0
    );
    assert_eq!(indexed.state.players[p.index()].life, 20);

    g.move_object(artifact, Zone::Exile);
    g.move_object(artifact, Zone::Graveyard);
    reject(&mut g, action);
    assert!(g.legal_actions().contains(&route(&g, artifact)));
}

#[test]
fn countered_paid_artifact_never_gives_a_later_cast_finality() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Clamorous Ironclad", Zone::Graveyard);
    let negate = put(&mut g, p.other(), "Negate", Zone::Hand);
    let paid = route(&g, artifact);
    act(&mut g, paid);
    pay(&mut g);
    choose_cost(&mut g, CastCostClause::Life(3));
    act(&mut g, Action::Pass);
    cast(&mut g, negate, Some(Target::Spell(artifact)));
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life, 17);

    g.move_object(provider, Zone::Graveyard);
    g.grant_graveyard_permission(p, g.object_ref(artifact), GraveyardCastKind::Cast);
    cast(&mut g, artifact, None);
    settle(&mut g);
    assert_eq!(g.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(g.counter_amounts(artifact).get(CounterKind::Finality), 0);
    assert_eq!(g.state.players[p.index()].life, 17);
}

const PHYREXIAN_PAYMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        phyrexian_spell_symbol: Some(ChoiceColor::Black),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn printed_phyrexian_spell_pays_exactly_one_symbol_with_life_or_mana() {
    let card = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PHYREXIAN_PAYMENT)]);
    let mana_route = Action::ChooseSpellCost { cost: 0 };
    let life_route = Action::ChooseSpellCost { cost: 1 };
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Phyrexian Arena", Zone::Hand);
        let announce = Action::AnnounceCast { card: spell };
        let full_mana = [0, 0, 2, 0, 0, 1];
        let one_black = [0, 0, 1, 0, 0, 1];

        let mut short = game.clone();
        short.state.players[player.index()].mana = one_black;
        short.state.players[player.index()].life = 1;
        reject(&mut short, announce.clone());
        short.state.players[player.index()].life = 5;
        short.state.players[player.index()].mana = [0, 0, 0, 0, 0, 3];
        reject(&mut short, announce.clone());
        short.state.players[player.index()].mana = one_black;
        act(&mut short, announce.clone());
        reject(&mut short, mana_route.clone());
        assert!(short.legal_actions().contains(&life_route));

        game.state.players[player.index()].mana = full_mana;
        game.state.players[player.index()].life = 5;
        act(&mut game, announce);
        assert_eq!(game.state.pending, Pending::SpellCost { player });
        let choices = game.observe(player).cost_choices;
        assert_eq!(choices[0].cost.colored, [0, 0, 2, 0, 0, 0]);
        assert_eq!(choices[0].phyrexian_life, None);
        assert_eq!(choices[1].cost.colored, [0, 0, 1, 0, 0, 0]);
        assert_eq!(choices[1].phyrexian_life, Some(2));
        assert_eq!(choices[0].cost.generic, 1);
        assert_eq!(choices[1].cost.generic, 1);
        assert!(game.observe(player.other()).cost_choices.is_empty());
        reject(&mut game, Action::ChooseSpellCost { cost: 2 });

        let before_choice = game.snapshot();
        let mut mana = game.clone();
        act(&mut mana, mana_route.clone());
        act(&mut mana, Action::PayCosts { payment: full_mana });
        assert_eq!(mana.state.players[player.index()].life, 5);
        assert_eq!(mana.state.stack.last().unwrap().mana_value(), 3);

        let mut indexed = game.clone();
        let slot = game
            .legal_actions()
            .iter()
            .position(|action| *action == life_route)
            .unwrap();
        indexed.apply_index(player, game.revision(), slot).unwrap();
        act(&mut game, life_route.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert_eq!(game.state.players[player.index()].life, 5);
        act(&mut game, Action::BeginOrderedCosts);
        choose_cost(&mut game, CastCostClause::Life(2));
        assert_eq!(game.state.players[player.index()].life, 3);
        choose_cost(&mut game, CastCostClause::Mana);
        act(&mut game, Action::PayCosts { payment: one_black });
        assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 1, 0, 0, 0]);
        settle(&mut game);
        assert!(game.on_battlefield(spell));

        indexed.restore(&before_choice).unwrap();
        assert_eq!(indexed.state.players[player.index()].life, 5);
        assert!(indexed.legal_actions().contains(&life_route));
        assert!(indexed.legal_actions().contains(&mana_route));
    }
}

#[test]
fn phyrexian_spell_cost_still_applies_when_played_normally_from_exile() {
    let card = Card::from_name("Phyrexian Arena").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PHYREXIAN_PAYMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Phyrexian Arena", Zone::Exile);
    let action = Action::AnnounceExile { card: spell };
    reject(&mut game, action.clone());
    game.grant_exile_play_permission(player, game.object_ref(spell), false);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 1];
    game.state.players[player.index()].life = 4;
    act(&mut game, action);
    reject(&mut game, Action::ChooseSpellCost { cost: 0 });
    act(&mut game, Action::ChooseSpellCost { cost: 1 });
    act(&mut game, Action::BeginOrderedCosts);
    choose_cost(&mut game, CastCostClause::Mana);
    pay(&mut game);
    choose_cost(&mut game, CastCostClause::Life(2));
    settle(&mut game);
    assert!(game.on_battlefield(spell));
    assert_eq!(game.state.players[player.index()].life, 2);
}
