//! Intrinsic and granted combat-damage triggers share exact player and planeswalker receipts.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const DAMAGE: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(
        PlayerSet::Controller,
        AmountValue::DamageEventAmount,
    )],
};
const BODY: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    ..CardRules::EMPTY
};
const INTRINSIC: CardRules = CardRules {
    triggers: &[DAMAGE],
    ..BODY
};
const GRANT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrantTargetTriggerUntilEndOfTurn(0)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(
            &TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        ),
        ..DAMAGE
    }],
    ..CardRules::EMPTY
};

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

fn setup(granted: bool) -> (Game, Player, ObjectRef, Option<ObjectRef>) {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        if granted {
            "Goblin Javelineer"
        } else {
            "Hill Giant"
        },
        Zone::Battlefield,
    );
    let dealer = game.object_ref(source);
    let grantor = if granted {
        let spell = put(&mut game, player.other(), "Opt", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Card(source)));
        let exact_spell = game.object_ref(spell);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        Some(exact_spell)
    } else {
        None
    };
    (game, player, dealer, grantor)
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

#[test]
fn greatwurm_uses_the_same_damage_receipt_for_the_exact_combat_dealer() {
    let p = Player::P0;
    for blocked in [false, true] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Quilled Greatwurm", Zone::Battlefield);
        let id = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let dealer = g.object_ref(id);
        let block = blocked.then(|| Action::Block {
            attacker: id,
            blocker: put(&mut g, p.other(), "Aegis Turtle", Zone::Battlefield),
        });
        combat_damage(&mut g, Action::Attack { card: id }, block);
        assert_eq!(g.state.stack.len(), 1);
        let trigger = &g.state.stack[0];
        assert_eq!(trigger.source.unwrap().object, g.object_ref(source));
        assert!(trigger.targets.is_empty());
        let receipt = trigger.creature_combat_event.as_ref().unwrap();
        assert_eq!((receipt.dealer, receipt.amount), (dealer, 3));

        let mut returned = g.clone();
        returned.move_object(id, Zone::Exile);
        returned.move_object(id, Zone::Battlefield);
        assert_ne!(returned.object_ref(id), dealer);
        settle(&mut returned);
        assert_eq!(returned.counter_count(id, CounterKind::PlusOne), 0);

        g.move_object(source, Zone::Graveyard);
        g.change_controller(dealer, p.other());
        settle(&mut g);
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 3);
    }
}

#[test]
fn intrinsic_and_granted_player_and_lethal_planeswalker_damage_keep_actual_amount() {
    let grant_card = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &INTRINSIC),
        (Card::from_name("Goblin Javelineer").unwrap(), &BODY),
        (grant_card, &GRANT),
    ]);
    for granted in [false, true] {
        let (root, player, dealer, grantor) = setup(granted);
        let defender = player.other();
        for hit_walker in [false, true] {
            let mut game = root.clone();
            let recipient = hit_walker.then(|| walker(&mut game, defender));
            let attack = match recipient {
                Some(defender) => Action::AttackPlaneswalker {
                    card: dealer.card,
                    defender,
                },
                None => Action::Attack { card: dealer.card },
            };
            combat_damage(&mut game, attack, None);

            let view = &game.state.stack;
            assert_eq!(view.len(), 1);
            let trigger = &view[0];
            assert_eq!(trigger.controller, player);
            assert_eq!(trigger.source.unwrap().object, dealer);
            assert!(trigger.targets.is_empty());
            let receipt = trigger.creature_combat_event.as_ref().unwrap();
            assert_eq!((receipt.dealer, receipt.amount), (dealer, 3));
            assert_eq!(
                trigger.attachment_trigger.as_ref().map(|grant| (
                    grant.grantor,
                    grant.recipient,
                    grant.granting_card,
                    grant.granted,
                )),
                grantor.map(|grantor| (grantor, dealer, grant_card, true))
            );
            if let Some(walker) = recipient {
                assert_eq!(game.object_view(walker.card).zone, Zone::Graveyard);
                assert_eq!(trigger.event_object.as_ref().unwrap().object, walker);
                assert_eq!(game.state.players[defender.index()].life, STARTING_LIFE);
            } else {
                let hit = trigger.damage_event.unwrap();
                assert_eq!(
                    (hit.dealer, hit.player, hit.amount, hit.combat),
                    (Some(dealer), defender, 3, true)
                );
                assert_eq!(game.state.players[defender.index()].life, STARTING_LIFE - 3);
            }
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 3);
        }
    }
}

#[test]
fn misses_creature_and_battle_damage_prevented_combat_noncombat_and_zero() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &INTRINSIC),
        (Card::from_name("Goblin Javelineer").unwrap(), &BODY),
        (Card::from_name("Opt").unwrap(), &GRANT),
    ]);
    for granted in [false, true] {
        let (root, player, dealer, _) = setup(granted);
        let defender = player.other();

        let mut blocked = root.clone();
        let blocker = put(&mut blocked, defender, "Aegis Turtle", Zone::Battlefield);
        combat_damage(
            &mut blocked,
            Action::Attack { card: dealer.card },
            Some(Action::Block {
                attacker: dealer.card,
                blocker,
            }),
        );
        assert_eq!(blocked.object_view(blocker).damage, 3);
        assert!(blocked.state.stack.is_empty());

        let mut besieged = root.clone();
        let battle = put(
            &mut besieged,
            player,
            "@fixture/siege-front",
            Zone::Battlefield,
        );
        besieged.add_counter(battle, CounterKind::Defense, 6);
        let battle = besieged.object_ref(battle);
        besieged.set_battle_protector(battle, defender);
        combat_damage(
            &mut besieged,
            Action::AttackBattle {
                card: dealer.card,
                defender: battle,
            },
            None,
        );
        assert_eq!(besieged.counter_count(battle.card, CounterKind::Defense), 3);
        assert!(besieged.state.stack.is_empty());

        let mut prevented = root.clone();
        let protected = walker(&mut prevented, defender);
        prevented.state.objects[protected.card as usize].gained_keywords =
            Keywords::protection_from_color(ChoiceColor::Red);
        combat_damage(
            &mut prevented,
            Action::AttackPlaneswalker {
                card: dealer.card,
                defender: protected,
            },
            None,
        );
        assert_eq!(
            prevented.counter_count(protected.card, CounterKind::Loyalty),
            2
        );
        assert!(prevented.state.stack.is_empty());

        let mut direct = root;
        let source = direct.damage_source(dealer.card);
        direct.apply_damage_batch(&[
            DamageEvent {
                source,
                target: Target::Player(defender),
                amount: 2,
                combat: false,
                preventable: true,
            },
            DamageEvent {
                source,
                target: Target::Player(defender),
                amount: 0,
                combat: true,
                preventable: true,
            },
        ]);
        assert_eq!(
            direct.state.players[defender.index()].life,
            STARTING_LIFE - 2
        );
        assert!(direct.state.pending_triggers.is_empty());
    }
}
