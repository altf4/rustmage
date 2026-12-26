//! Private simultaneous discards give their actual count to subsequent effects.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const SOURCE: &str = "Goblin Piker";
const NEHEB: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DiscardAnyRememberCount(PlayerSet::Controller),
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::AddRetainedManaScaled {
                color: ChoiceColor::Red as u8,
                amount: AmountValue::MovedCount,
                retention: ManaRetention::Turn,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const fn red(amount: u32) -> Mana {
    [0, 0, 0, amount, 0, 0]
}

fn begin(player: Player) -> (Game, CardId) {
    let mut game = scenario(player);
    for participant in &mut game.state.players {
        participant.mana = [0; 6];
    }
    let source = put(&mut game, player, SOURCE, Zone::Battlefield);
    (game, source)
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn combat_damage(game: &mut Game, attack: Action, block: Option<Action>) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, attack);
    act(game, Action::FinishAttackers);
    pass_pair(game);
    if let Some(block) = block {
        act(game, block);
    }
    act(game, Action::FinishBlockers);
    pass_pair(game);
}

fn walker(game: &mut Game, player: Player) -> ObjectRef {
    let id = put(
        game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(id, CounterKind::Loyalty, 2);
    game.object_ref(id)
}

fn fork_action(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn private_optional_discard_counts_its_exact_batch_and_retains_only_that_red_mana_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &NEHEB)]);
    let p = Player::P0;
    let (mut game, source) = begin(p);
    let hand = ["Shock", "Opt", "Forest"].map(|name| put(&mut game, p, name, Zone::Hand));
    let hidden = put(&mut game, p.other(), "Murder", Zone::Hand);
    let land = put(&mut game, p, "Mountain", Zone::Battlefield);
    combat_damage(&mut game, Action::Attack { card: source }, None);
    assert_eq!(
        game.state.players[p.other().index()].life,
        STARTING_LIFE - 5
    );
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].controller, p);
    game.move_object(source, Zone::Exile);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(p));
    assert!(game.observe(p.other()).effect_choice.is_none());
    let choice = game.observe(p).effect_choice.unwrap();
    assert!(choice.optional);
    assert_eq!(choice.candidates, hand.map(|card| game.object_ref(card)));
    reject(&mut game, Action::Discard { card: hidden });

    let mut declined = game.clone();
    fork_action(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(declined.state.players[p.index()].mana, red(0));
    assert!(
        hand.iter()
            .all(|&id| declined.object_view(id).zone == Zone::Hand)
    );

    for card in [hand[0], hand[2]] {
        fork_action(&mut game, Action::Discard { card });
        reject(&mut game, Action::Discard { card });
        assert!(
            hand.iter()
                .all(|&id| game.object_view(id).zone == Zone::Hand)
        );
        assert!(game.observe(p.other()).effect_choice.is_none());
    }
    let selected = game.observe(p).effect_choice.unwrap().selected[p.index()].clone();
    assert_eq!(
        selected,
        [game.object_ref(hand[0]), game.object_ref(hand[2])]
    );
    fork_action(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    assert_eq!(game.object_view(hand[0]).zone, Zone::Graveyard);
    assert_eq!(game.object_view(hand[1]).zone, Zone::Hand);
    assert_eq!(game.object_view(hand[2]).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_discarded_this_turn, 2);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.state.players[p.index()].mana, red(2));
    let lots = game.observe(p).mana_lots;
    assert_eq!(lots.len(), 1);
    assert_eq!(lots[0].retention, ManaRetention::Turn);
    assert_eq!(lots[0].amounts, red(2));

    act(&mut game, Action::TapMana { card: land });
    assert_eq!(game.state.players[p.index()].mana, red(3));
    for step in [Step::EndCombat, Step::Main2, Step::End] {
        pass_pair(&mut game);
        assert_eq!(game.state.step, step);
        assert_eq!(game.state.players[p.index()].mana, red(2));
    }
    pass_pair(&mut game);
    assert_eq!(game.state.active, p.other());
    assert_eq!(game.state.players[p.index()].mana, red(0));
    assert!(game.observe(p).mana_lots.is_empty());
}

#[test]
fn lethal_planeswalker_damage_counts_a_redirected_discard_and_grants_mana_when_the_draw_is_replaced()
 {
    let _rules = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &NEHEB)]);
    let p = Player::P1;
    let (mut game, source) = begin(p);
    let victim = walker(&mut game, p.other());
    let discard = put(&mut game, p, "Shock", Zone::Hand);
    let top = ["Island", "Mountain"].map(|name| put(&mut game, p, name, Zone::Library));
    put(&mut game, p, "Eruth, Tormented Prophet", Zone::Battlefield);
    put(
        &mut game,
        p.other(),
        "Leyline of the Void",
        Zone::Battlefield,
    );
    combat_damage(
        &mut game,
        Action::AttackPlaneswalker {
            card: source,
            defender: victim,
        },
        None,
    );
    assert_eq!(game.object_view(victim.card).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.players[p.other().index()].life, STARTING_LIFE);
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    act(&mut game, Action::DeclineEffectPayment);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Exile);
    assert!(
        top.iter()
            .all(|&id| game.object_view(id).zone == Zone::Exile)
    );
    assert_eq!(game.state.players[p.index()].cards_discarded_this_turn, 1);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.state.players[p.index()].mana, red(1));
    assert_eq!(game.state.players[p.other().index()].mana, red(0));
}

#[test]
fn prevented_planeswalker_damage_and_creature_or_battle_combat_do_not_offer_the_discard() {
    let _rules = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &NEHEB)]);
    let p = Player::P0;
    let (root, source) = begin(p);
    let mut prevented = root.clone();
    let protected = walker(&mut prevented, p.other());
    prevented.state.objects[protected.card as usize].gained_keywords =
        Keywords::protection_from_color(ChoiceColor::Red);
    combat_damage(
        &mut prevented,
        Action::AttackPlaneswalker {
            card: source,
            defender: protected,
        },
        None,
    );
    assert!(prevented.state.stack.is_empty());
    assert_eq!(
        prevented.counter_count(protected.card, CounterKind::Loyalty),
        2
    );

    let mut blocked = root.clone();
    let blocker = put(&mut blocked, p.other(), "Aegis Turtle", Zone::Battlefield);
    combat_damage(
        &mut blocked,
        Action::Attack { card: source },
        Some(Action::Block {
            attacker: source,
            blocker,
        }),
    );
    assert!(blocked.state.stack.is_empty());
    assert_eq!(blocked.object_view(blocker).zone, Zone::Graveyard);

    let mut battle = root;
    let defender = put(&mut battle, p, "@fixture/siege-front", Zone::Battlefield);
    battle.add_counter(defender, CounterKind::Defense, 6);
    let defender = battle.object_ref(defender);
    battle.set_battle_protector(defender, p.other());
    combat_damage(
        &mut battle,
        Action::AttackBattle {
            card: source,
            defender,
        },
        None,
    );
    assert!(battle.state.stack.is_empty());
    assert_eq!(battle.counter_count(defender.card, CounterKind::Defense), 1);
}
