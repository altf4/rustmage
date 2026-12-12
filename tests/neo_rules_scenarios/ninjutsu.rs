//! Hand-origin grants retain the creature card as the source of ninjutsu.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const NINJUTSU: ActivatedAbility = ActivatedAbility::ninjutsu(ManaCost {
    generic: 2,
    colored: [0, 1, 1, 0, 0, 0],
});

const GRANTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::HandCreatureActivation(0)],
}];
const GRANTOR: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[NINJUTSU],
    static_groups: GRANTS,
    extras: &CardExtras {
        static_ability_groups: GRANTS,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OncePerTurn(&TriggerCondition::NinjutsuActivated),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const DISCOUNTS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::NinjutsuActivationReduction(1)],
}];
const DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: DISCOUNTS,
    extras: &CardExtras {
        static_ability_groups: DISCOUNTS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn grant(game: &Game, source: CardId, giver: CardId) -> Action {
    Action::AnnounceCreatureGrant {
        source: game.object_ref(source),
        grantor: game.object_ref(giver),
        ability: 0,
    }
}

fn unblocked_attack(game: &mut Game, attacker: CardId) {
    game.begin_step(Step::BeginCombat);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(game, Action::FinishBlockers);
}

fn pay_return(game: &mut Game, returned: CardId) {
    let object = game.object_ref(returned);
    act(game, Action::ChooseAdditionalCost { object });
    pay(game);
}

#[test]
fn granted_ninjutsu_qualifies_its_owner_and_reveals_only_the_announced_card() {
    let _rules =
        fixture_rules::activate(&[(Card::GoblinPiker, &GRANTOR), (Card::HillGiant, &DISCOUNT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let giver = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
        let hand = put(&mut game, player, "Bear Cub", Zone::Hand);
        let instant = put(&mut game, player, "Shock", Zone::Hand);
        let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Hand);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let action = grant(&game, hand, giver);
        reject(&mut game, action.clone());
        unblocked_attack(&mut game, attacker);
        game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 1];
        reject(&mut game, action.clone());
        put(&mut game, player, "Hill Giant", Zone::Battlefield);
        for other in [instant, foreign, attacker] {
            let illegal = grant(&game, other, giver);
            reject(&mut game, illegal);
        }
        assert!(
            !game
                .observe(player.other())
                .known_hand
                .contains(&game.object_ref(hand))
        );
        assert!(
            !game
                .observe(player.other())
                .objects
                .iter()
                .any(|o| o.id == hand)
        );
        let start = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action.clone());
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert!(
            game.observe(player.other())
                .known_hand
                .contains(&game.object_ref(hand))
        );
        pay_return(&mut game, attacker);
        assert_eq!(game.object_view(attacker).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        assert_eq!(game.state.stack.len(), 2);
        game.move_object(giver, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(hand).zone, Zone::Battlefield);
        assert!(game.object_view(hand).tapped);
        assert!(game.state.attackers.iter().any(|a| a.card == hand));
        assert_eq!(game.state.players[player.index()].life, 23);
        indexed.restore(&start).unwrap();
        assert!(
            !indexed
                .observe(player.other())
                .known_hand
                .contains(&indexed.object_ref(hand))
        );
        indexed.move_object(giver, Zone::Hand);
        reject(&mut indexed, action.clone());
    }
}

#[test]
fn printed_and_granted_ninjutsu_share_the_discount_and_per_incarnation_turn_limit() {
    let _rules =
        fixture_rules::activate(&[(Card::GoblinPiker, &GRANTOR), (Card::HillGiant, &DISCOUNT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let giver = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let kaito = put(&mut game, player, "Kaito, Bane of Nightmares", Zone::Hand);
    unblocked_attack(&mut game, attacker);
    game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 0];
    let planeswalker_grant = grant(&game, kaito, giver);
    reject(&mut game, planeswalker_grant);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: kaito,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay_return(&mut game, attacker);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    let action = grant(&game, attacker, giver);
    game.state.players[player.index()].mana = [0, 1, 1, 0, 0, 1];
    act(&mut game, action);
    pay_return(&mut game, kaito);
    assert_eq!(
        game.state.stack.len(),
        1,
        "second activation in the same turn"
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.object_view(attacker).zone, Zone::Battlefield);
    assert_eq!(game.object_view(kaito).zone, Zone::Hand);
}

#[test]
fn hand_knowledge_survives_private_choices_until_last_ninjutsu_leaves_the_stack() {
    const COUNTER_ABILITY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNTER_ABILITY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attackers =
        ["Grizzly Bears", "Bear Cub"].map(|name| put(&mut game, player, name, Zone::Battlefield));
    let kaito = put(&mut game, player, "Kaito, Bane of Nightmares", Zone::Hand);
    let source = game.object_ref(kaito);
    let damage_targets = [0; 2].map(|_| put(&mut game, player, "Hill Giant", Zone::Battlefield));
    let other = player.other();
    let counters = [0; 2].map(|_| put(&mut game, player, "Shock", Zone::Hand));
    let spites = [0; 2].map(|_| put(&mut game, player, "Volcanic Spite", Zone::Hand));
    game.begin_step(Step::BeginCombat);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in attackers {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::FinishBlockers);
    game.state.players[player.index()].mana = [8; 6];
    for card in attackers {
        act(
            &mut game,
            Action::AnnounceActivate {
                card: kaito,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        pay_return(&mut game, card);
    }
    let after_payments = game.snapshot();
    for (i, (counter, spite)) in counters.into_iter().zip(spites).enumerate() {
        let top = game.state.stack.last().unwrap().id;
        cast(&mut game, counter, Some(Target::Stack(top)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.stack.len(), 1 - i);
        cast(&mut game, spite, Some(Target::Card(damage_targets[i])));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        let object = game.object_ref(attackers[i]);
        let action = Action::BottomHandCard { object };
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, action);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(
            indexed.observe(other).known_hand,
            game.observe(other).known_hand
        );
        let public = game.observe(other);
        assert_eq!(public.known_hand.contains(&source), i == 0);
        assert_eq!(public.objects.iter().any(|o| o.reference == source), i == 0);
    }
    game.restore(&after_payments).unwrap();
    assert_eq!(game.state.stack.len(), 2);
    assert!(
        game.observe(other)
            .objects
            .iter()
            .any(|o| o.reference == source)
    );
}

#[test]
fn courtyard_mana_checks_the_card_in_hand_that_owns_the_ninjutsu_ability() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &GRANTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let courtyard = put(&mut game, player, "Secluded Courtyard", Zone::Hand);
    act(&mut game, Action::PlayLand { card: courtyard });
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    let grantor = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let matching = put(&mut game, player, "Bear Cub", Zone::Hand);
    let unrelated = put(&mut game, player, "Hill Giant", Zone::Hand);
    unblocked_attack(&mut game, attacker);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 2];
    act(
        &mut game,
        Action::AnnounceMana {
            card: courtyard,
            ability: 1,
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    pay(&mut game);
    let wrong_type = grant(&game, unrelated, grantor);
    reject(&mut game, wrong_type);
    let action = grant(&game, matching, grantor);
    act(&mut game, action);
    pay_return(&mut game, attacker);
    settle(&mut game);
    assert!(game.on_battlefield(matching));
    assert_eq!(game.object_view(attacker).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}
