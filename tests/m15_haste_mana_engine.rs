//! Haste granted by spending particular mana belongs to the exact paid spell.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, generic};
use rustmage_core::{cards::*, engine::*};

#[test]
fn staged_haste_payment_updates_the_spell_packet_as_well_as_its_live_keywords() {
    let p = Player::P0;
    let mut game = scenario(p);
    let orb = put(
        &mut game,
        p,
        "Carnelian Orb of Dragonkind",
        Zone::Battlefield,
    );
    let dragon = put(&mut game, p, "Shivan Dragon", Zone::Hand);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 4];
    act(
        &mut game,
        Action::ActivateMana {
            card: orb,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 1, 0, 0],
        },
    );
    act(&mut game, Action::AnnounceCast { card: dragon });
    pay(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::HASTE));
    assert!(
        game.state
            .stack
            .last()
            .unwrap()
            .source_keywords
            .contains(Keywords::HASTE)
    );
    settle(&mut game);
    assert!(game.keywords(dragon).contains(Keywords::HASTE));
}

const TWO: Mana = [0, 0, 0, 0, 0, 2];
const SERVANT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(TWO),
            quality: &ManaQuality {
                restriction: ManaRestriction::Unrestricted,
                spell_bonus: ManaSpellBonus::CreatureHaste,
                retention: ManaRetention::Step,
            },
        })],
    )],
    ..CardRules::EMPTY
};

fn activate(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: TWO,
    }
}

fn pay_bear(game: &mut Game, card: CardId) {
    act(game, Action::AnnounceCast { card });
    act(
        game,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 1],
        },
    );
}

#[test]
fn split_mana_hastens_two_non_dragons_and_expires_at_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SERVANT)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        game.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
        let servant = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
        let source = game.object_ref(servant);
        let first = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        let second = put(&mut game, p, "Bear Cub", Zone::Hand);
        game.state.objects[servant as usize].summoning_sick = true;
        reject(&mut game, activate(servant));
        game.state.objects[servant as usize].summoning_sick = false;
        act(&mut game, activate(servant));
        assert_eq!(game.object_view(servant).zone, Zone::Graveyard);
        assert!(game.state.stack.is_empty());
        let view = game.observe(p);
        let lot = view
            .mana_lots
            .iter()
            .find(|lot| lot.spell_bonus == ManaSpellBonusView::CreatureHaste)
            .unwrap();
        assert_eq!(lot.amounts, TWO);
        // The public spending group omits a departed producer when no ability
        // distinguishes it. The engine still retains the exact original lot.
        let receipt = &game.mana_lots(p)[lot.lot];
        assert_eq!(receipt.quality.producer, Some(source));
        assert!(receipt.quality.creature_source);
        for (remaining, card) in [(1, first), (0, second)] {
            pay_bear(&mut game, card);
            assert_eq!(game.state.players[p.index()].mana[5], remaining);
            assert!(game.keywords(card).contains(Keywords::HASTE));
            assert!(
                game.state
                    .stack
                    .last()
                    .unwrap()
                    .source_keywords
                    .contains(Keywords::HASTE)
            );
            settle(&mut game);
            assert!(game.keywords(card).contains(Keywords::HASTE));
            assert!(game.can_declare_attacker(p, card));
        }
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
        for card in [first, second] {
            assert!(!game.keywords(card).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn identical_mana_colors_offer_a_real_spending_choice_and_preserve_the_unused_bonus() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SERVANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    let servant = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Hand);
    act(&mut game, activate(servant));
    pay_bear(&mut game, bear);
    assert_eq!(game.state.pending, Pending::ManaLotSpend { player: p });
    let save = game.snapshot();
    let spend = Action::ChooseManaLotSpend { amount: 1 };
    reject(&mut game, Action::ChooseManaLotSpend { amount: 2 });
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == spend)
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    drop(game);
    act(&mut raw, spend);
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&save).unwrap();
    act(&mut indexed, Action::ChooseManaLotSpend { amount: 0 });
    for (branch, haste, left) in [(&mut raw, true, 1), (&mut indexed, false, 2)] {
        settle(branch);
        assert_eq!(branch.keywords(bear).contains(Keywords::HASTE), haste);
        let view = branch.observe(p);
        let lot = view
            .mana_lots
            .iter()
            .find(|l| l.spell_bonus == ManaSpellBonusView::CreatureHaste)
            .unwrap();
        assert_eq!(lot.amounts[5], left);
    }
}

#[test]
fn a_creature_can_pay_only_its_kicker_with_the_bonus_mana_during_announcement() {
    const KICK: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        extras: &CardExtras {
            kicker_cost: Some(generic(2)),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GoblinPiker, &SERVANT), (Card::LlanowarElves, &KICK)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    let servant = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let elf = spawn(&mut game, p, Card::LlanowarElves, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: elf });
    act(&mut game, Action::ChooseKicker { pay: true });
    act(&mut game, activate(servant));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert!(game.keywords(elf).contains(Keywords::HASTE));
    act(&mut game, Action::TapMana { card: elf });
    assert_eq!(game.state.players[p.index()].mana[4], 1);
}

#[test]
fn noncreature_spells_can_spend_the_mana_without_hastening_their_tokens_or_later_forms() {
    use rustmage_core::engine::temporary_copy::CopyDeadline;
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &SERVANT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    let servant = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    act(&mut game, activate(servant));
    let mut stone = game.clone();
    let card = put(&mut stone, p, "Mind Stone", Zone::Hand);
    act(&mut stone, Action::AnnounceCast { card });
    act(&mut stone, Action::PayCosts { payment: TWO });
    assert!(!stone.keywords(card).contains(Keywords::HASTE));
    settle(&mut stone);
    stone.apply_temporary_copy(
        stone.object_ref(card),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    assert!(!stone.keywords(card).contains(Keywords::HASTE));
    let card = put(&mut game, p, "Servo Exhibition", Zone::Hand);
    cast(&mut game, card, None);
    settle(&mut game);
    let tokens: Vec<_> = game
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Zone::Battlefield && object.is_token())
        .map(|(id, _)| id as CardId)
        .collect();
    assert_eq!(tokens.len(), 2);
    for token in tokens {
        assert!(!game.keywords(token).contains(Keywords::HASTE));
    }
}
