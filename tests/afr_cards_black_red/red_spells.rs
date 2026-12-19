use super::{replay_observed_choice, support::*};
use rustmage_core::{
    cards::{Card, Counters},
    engine::*,
};

#[test]
fn two_different_damage_budgets_survive_serialization_and_respect_the_counter_response() {
    const MISSILE: Card = Card::from_catalogue_id(8574);
    const SWARM: Card = Card::from_catalogue_id(8575);
    let player = Player::P0;
    for (card, total) in [(MISSILE, 3), (SWARM, 8)] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, card, Zone::Hand);
        let counter = put(&mut game, player.other(), "Negate", Zone::Hand);
        let first = put(
            &mut game,
            player.other(),
            "Gigantosaurus",
            Zone::Battlefield,
        );
        let second = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        if card == SWARM {
            assert_eq!(
                game.observe(player)
                    .x_choice
                    .unwrap()
                    .intervals
                    .last()
                    .unwrap()
                    .maximum,
                2
            );
            reject(&mut game, Action::ChooseX { value: 3 });
            act(&mut game, Action::ChooseX { value: 2 });
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(player.other()),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(first),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(second),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let domain = game.legal_action_space().target_amount.unwrap();
        assert_eq!(game.observe(player).target_amount, Some(domain));
        assert_eq!((domain.minimum, domain.maximum), (1, total - 1));
        reject(&mut game, Action::AllocateTargetAmount { amount: total });
        replay_observed_choice(&mut game, Action::AllocateTargetAmount { amount: 1 });
        act(
            &mut game,
            Action::AllocateTargetAmount { amount: total - 1 },
        );
        pay(&mut game);
        let mut answered = game.clone();
        if answered.actor() != Some(player.other()) {
            act(&mut answered, Action::Pass);
        }
        cast(&mut answered, counter, Some(Target::Spell(spell)));
        for (mut branch, resolves) in [(game, true), (answered, card == MISSILE)] {
            settle(&mut branch);
            let result = branch.observe(player.other());
            assert_eq!(
                result
                    .objects
                    .iter()
                    .find(|o| o.id == first)
                    .unwrap()
                    .damage,
                if resolves { 1 } else { 0 }
            );
            assert_eq!(
                result
                    .objects
                    .iter()
                    .find(|o| o.id == second)
                    .unwrap()
                    .damage,
                if resolves { i128::from(total - 1) } else { 0 }
            );
        }
    }
}

#[test]
fn dragons_fire_uses_the_chosen_dragons_last_power_after_slip_out_the_back() {
    let p = Player::P0;
    let mut game = scenario(p);
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Gigantosaurus", Zone::Battlefield);
    let fire = put(&mut game, p, "Dragon's Fire", Zone::Hand);
    let slip = put(&mut game, p, "Slip Out the Back", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: fire });
    act(&mut game, Action::ChooseCastBehold { pay: true });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    pay(&mut game);
    let costs = game.observe(p).cast_costs.unwrap();
    let clause = costs
        .clauses
        .iter()
        .position(|c| c.clause == CastCostClause::Behold("Dragon"))
        .unwrap() as u16;
    act(&mut game, Action::ChooseCastCost { clause });
    let source = game.object_ref(dragon);
    replay_observed_choice(&mut game, Action::ChooseBeholdCost { object: source });
    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.object_view(victim).damage, 5);
    cast(&mut game, slip, Some(Target::Card(dragon)));
    act(&mut game, Action::Pass);
    replay_observed_choice(&mut game, Action::Pass);
    assert_eq!(game.object_ref(dragon), source);
    assert_eq!(game.object_view(dragon).zone, Zone::PhasedOut);
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 6);
}

#[test]
fn the_optional_dragon_reveal_keeps_the_hand_private_until_that_cost_is_paid() {
    const DRAGONS_FIRE: Card = Card::from_catalogue_id(8559);
    const INFERNO: Card = Card::from_catalogue_id(8571);
    for reveal in [false, true] {
        let player = Player::P1;
        let mut game = scenario(player);
        let dragon = spawn(&mut game, player, INFERNO, Zone::Hand);
        let spell = spawn(&mut game, player, DRAGONS_FIRE, Zone::Hand);
        let target = put(
            &mut game,
            player.other(),
            "Gigantosaurus",
            Zone::Battlefield,
        );
        act(&mut game, Action::AnnounceCast { card: spell });
        replay_observed_choice(&mut game, Action::ChooseCastBehold { pay: reveal });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut game);
        let original = game.object_ref(dragon);
        assert!(
            game.observe(player.other())
                .objects
                .iter()
                .all(|o| o.id != dragon)
        );
        if reveal {
            let costs = game.observe(player).cast_costs.unwrap();
            let clause = costs
                .clauses
                .iter()
                .position(|r| r.clause == CastCostClause::Behold("Dragon"))
                .unwrap() as u16;
            act(&mut game, Action::ChooseCastCost { clause });
            replay_observed_choice(&mut game, Action::ChooseBeholdCost { object: original });
        }
        assert_eq!(
            game.observe(player.other()).known_hand.contains(&original),
            reveal
        );
        settle(&mut game);
        assert_eq!(
            game.observe(player)
                .objects
                .iter()
                .find(|o| o.id == target)
                .unwrap()
                .damage,
            if reveal { 6 } else { 3 }
        );
    }
}

#[test]
fn sacrificing_the_orb_exposes_its_seven_cards_to_its_controller_and_only_the_chosen_dragon_publicly()
 {
    const ORB: Card = Card::from_catalogue_id(8577);
    const INFERNO: Card = Card::from_catalogue_id(8571);
    let player = Player::P1;
    let mut game = scenario(player);
    let orb = spawn(&mut game, player, ORB, Zone::Battlefield);
    let outside = put(&mut game, player, "Shivan Dragon", Zone::Library);
    let ordinary = [
        "Mountain",
        "Swamp",
        "Island",
        "Forest",
        "Plains",
        "Grizzly Bears",
    ]
    .map(|n| put(&mut game, player, n, Zone::Library));
    let dragon = spawn(&mut game, player, INFERNO, Zone::Library);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: orb,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    assert_eq!(
        game.observe(player.other())
            .objects
            .iter()
            .find(|o| o.id == orb)
            .unwrap()
            .zone,
        Zone::Graveyard
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let own = game.observe(player).library_selection.unwrap();
    assert_eq!(own.remaining.len(), 7);
    assert_eq!(own.candidates, [game.object_ref(dragon)]);
    assert!(game.observe(player.other()).library_selection.is_none());
    for card in [outside, ordinary[5]] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    replay_observed_choice(&mut game, Action::SelectLibrary { card: dragon });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    let visible = game.observe(player.other());
    assert!(
        visible
            .objects
            .iter()
            .any(|o| o.id == dragon && o.zone == Zone::Hand)
    );
    assert!(visible.objects.iter().all(|o| !ordinary.contains(&o.id)));
}

#[test]
fn orb_mana_can_cast_dragon_spells_or_fund_dragon_permanents_but_cannot_pay_renew() {
    for player in [Player::P0, Player::P1] {
        let mut base = scenario(player);
        let orb = put(&mut base, player, "Orb of Dragonkind", Zone::Battlefield);
        let living = put(&mut base, player, "Shivan Dragon", Zone::Battlefield);
        let dead = put(&mut base, player, "Kheru Goldkeeper", Zone::Graveyard);
        let spell = put(&mut base, player, "Shivan Dragon", Zone::Hand);
        let shock = put(&mut base, player, "Shock", Zone::Hand);
        base.state.players[player.index()].mana = [0, 1, 1, 0, 1, 2];
        for production in [[0, 0, 0, 2, 0, 0], [0, 0, 0, 1, 1, 0]] {
            let mut game = base.clone();
            replay_observed_choice(
                &mut game,
                Action::ActivateMana {
                    card: orb,
                    ability: 0,
                    payment: [0, 0, 0, 0, 0, 1],
                    counter_payment: Counters::default(),
                    production,
                },
            );
            let view = game.observe(player.other());
            assert!(game.object_view(orb).tapped);
            assert_eq!(view.mana_lots, game.observe(player).mana_lots);
            let mut restricted = [0; 6];
            for lot in &view.mana_lots {
                assert_eq!(lot.player, player);
                assert_eq!(
                    lot.restriction,
                    ManaRestrictionView::SubtypeSpellOrBattlefieldActivation("Dragon")
                );
                for (total, amount) in restricted.iter_mut().zip(lot.amounts) {
                    *total += amount;
                }
            }
            assert_eq!(restricted, production);
            let after_cost = [0, 1, 1, 0, 1, 1];
            assert_eq!(
                view.players[player.index()].mana,
                std::array::from_fn(|color| after_cost[color] + production[color])
            );
            reject(
                &mut game,
                Action::AnnounceActivate {
                    card: dead,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            reject(&mut game, Action::AnnounceCast { card: shock });
            let mut fire = game.clone();
            act(
                &mut fire,
                Action::AnnounceActivate {
                    card: living,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            pay(&mut fire);
            settle(&mut fire);
            assert_eq!(fire.object_view(living).power, 6);
            if production[3] == 2 {
                cast(&mut game, spell, None);
                settle(&mut game);
                assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
                assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            } else {
                reject(&mut game, Action::AnnounceCast { card: spell });
            }
        }
    }
}
