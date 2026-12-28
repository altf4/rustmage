use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const DRAW_ATTACK: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker],
    }],
    ..CardRules::EMPTY
};
const TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerOrPlaneswalkerTax {
            amount: 1,
            condition: StatValue::SourceUntapped,
        }],
    }],
    ..CardRules::EMPTY
};
const COMPANY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantAttackAlone],
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn reach_attackers(game: &mut Game) {
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("combat did not reach attacker declarations");
}

#[test]
fn aggregate_attack_requirement_qualifies_player_and_planeswalker_but_ignores_battles_and_taxes() {
    let _scope = fixture_rules::activate(&[
        (card("Arcane Signet"), &DRAW_ATTACK),
        (card("Mind Stone"), &TAX),
    ]);
    for player in [Player::P0, Player::P1] {
        let defender = player.other();
        let mut game = scenario(player);
        let trove = put(&mut game, defender, "Arcane Signet", Zone::Battlefield);
        let second_trove = put(&mut game, defender, "Arcane Signet", Zone::Battlefield);
        let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let walker = put(
            &mut game,
            defender,
            "Liliana, Dreadhorde General",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 6);
        let battle = spawn(
            &mut game,
            player,
            card("@fixture/siege-front"),
            Zone::Battlefield,
        );
        game.add_counter(battle, CounterKind::Defense, 6);
        game.set_battle_protector(game.object_ref(battle), defender);

        let mut removed = game.clone();
        removed.move_object(trove, Zone::Graveyard);
        removed.change_controller(removed.object_ref(second_trove), player);
        reach_attackers(&mut removed);
        act(&mut removed, Action::FinishAttackers);

        let mut taxed = game.clone();
        put(&mut taxed, defender, "Mind Stone", Zone::Battlefield);
        reach_attackers(&mut taxed);
        act(&mut taxed, Action::FinishAttackers);

        let mut large = game.clone();
        for _ in 0..68 {
            put(&mut large, player, "Forest", Zone::Battlefield);
        }
        reach_attackers(&mut large);
        reject(&mut large, Action::FinishAttackers);
        act(&mut large, Action::Attack { card: first });
        act(&mut large, Action::FinishAttackers);

        reach_attackers(&mut game);
        reject(&mut game, Action::FinishAttackers);
        let mut battle_only = game.clone();
        act(
            &mut battle_only,
            Action::AttackBattle {
                card: first,
                defender: game.object_ref(battle),
            },
        );
        reject(&mut battle_only, Action::FinishAttackers);
        act(&mut battle_only, Action::Attack { card: second });
        act(&mut battle_only, Action::FinishAttackers);

        let attack_walker = Action::AttackPlaneswalker {
            card: first,
            defender: game.object_ref(walker),
        };
        let saved = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == attack_walker)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, attack_walker);
        assert_eq!(game.snapshot(), indexed.snapshot());
        act(&mut game, Action::CancelAttackDeclaration);
        assert_eq!(game.snapshot(), saved);
        act(&mut indexed, Action::FinishAttackers);
    }
}

#[test]
fn aggregate_attack_requirement_respects_company_and_capacity_one_walkers() {
    let _scope = fixture_rules::activate(&[
        (card("Arcane Signet"), &DRAW_ATTACK),
        (card("Bear Cub"), &COMPANY),
    ]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    put(&mut game, defender, "Arcane Signet", Zone::Battlefield);
    put(
        &mut game,
        defender,
        "Tomik, Orzhov Lawmage",
        Zone::Battlefield,
    );
    put(&mut game, defender, "Storm, Windrider", Zone::Battlefield);
    let walker = put(
        &mut game,
        defender,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let walker = game.object_ref(walker);
    let flyer = put(&mut game, player, "Spectral Sailor", Zone::Battlefield);
    let company = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[flyer as usize].tapped = true;
    let mut alone = game.clone();
    reach_attackers(&mut alone);
    act(&mut alone, Action::FinishAttackers);

    game.state.objects[flyer as usize].tapped = false;
    reach_attackers(&mut game);
    reject(&mut game, Action::FinishAttackers);
    reject(&mut game, Action::Attack { card: flyer });
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: flyer,
            defender: walker,
        },
    );
    reject(
        &mut game,
        Action::AttackPlaneswalker {
            card: company,
            defender: walker,
        },
    );
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn aggregate_attack_requirement_checks_one_linear_provider_pass_for_a_raw_finish() {
    let _scope = fixture_rules::activate(&[(card("Arcane Signet"), &DRAW_ATTACK)]);
    let player = Player::P0;
    let defender = player.other();
    for (attackers, troves) in [(8, 1), (8, 24), (80, 1), (80, 24)] {
        let mut game = scenario(player);
        for _ in 0..troves {
            put(&mut game, defender, "Arcane Signet", Zone::Battlefield);
        }
        let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        for _ in 1..attackers {
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        reach_attackers(&mut game);
        Game::take_relation_reads();
        assert_eq!(
            game.apply(player, Action::FinishAttackers),
            Err(Error::IllegalAction)
        );
        let rows = Game::take_relation_reads();
        assert!(
            (troves..=3 * troves).contains(&rows),
            "{rows} provider probes for {troves} providers and {attackers} attackers"
        );
        act(&mut game, Action::Attack { card: first });
        act(&mut game, Action::FinishAttackers);
    }
}

const PLAYER_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerTax {
            amount: 1,
            condition: StatValue::SourceUntapped,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_battle_attacker_can_choose_company_that_uses_the_equally_cheap_walker_route() {
    let _scope = fixture_rules::activate(&[
        (card("Arcane Signet"), &DRAW_ATTACK),
        (card("Mind Stone"), &PLAYER_TAX),
        (card("Bear Cub"), &COMPANY),
    ]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    put(&mut game, defender, "Arcane Signet", Zone::Battlefield);
    put(&mut game, defender, "Mind Stone", Zone::Battlefield);
    let battle = spawn(
        &mut game,
        player,
        card("@fixture/siege-front"),
        Zone::Battlefield,
    );
    game.add_counter(battle, CounterKind::Defense, 6);
    game.set_battle_protector(game.object_ref(battle), defender);
    let walker = put(
        &mut game,
        defender,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    reach_attackers(&mut game);
    let attack_battle = Action::AttackBattle {
        card: first,
        defender: game.object_ref(battle),
    };
    let attack_walker = Action::AttackPlaneswalker {
        card: second,
        defender: game.object_ref(walker),
    };
    assert!(game.legal_actions().contains(&attack_battle));
    act(&mut game, attack_battle);
    act(&mut game, attack_walker);
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn an_oversized_company_declaration_does_not_count_one_walker_route_twice() {
    let _scope = fixture_rules::activate(&[
        (card("Arcane Signet"), &DRAW_ATTACK),
        (card("Mind Stone"), &PLAYER_TAX),
        (card("Bear Cub"), &COMPANY),
    ]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    put(&mut game, defender, "Arcane Signet", Zone::Battlefield);
    put(&mut game, defender, "Mind Stone", Zone::Battlefield);
    put(
        &mut game,
        defender,
        "Tomik, Orzhov Lawmage",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        defender,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for _ in 0..68 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    reach_attackers(&mut game);
    assert!(game.legal_actions().contains(&Action::FinishAttackers));
    act(&mut game, Action::FinishAttackers);
}
