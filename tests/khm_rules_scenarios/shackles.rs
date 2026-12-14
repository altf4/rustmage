use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object, one};
use rustmage_core::{cards::*, engine::*};

const STEAL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::GrantTargetTriggerUntilEndOfTurn(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SourceDealtDamage),
        targets: one(TargetRule::Filtered {
            base: &object(0),
            predicate: &TargetPredicate::EquipmentAttachedToSource,
        }),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
const GEAR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: one(TargetRule::Creature),
        program: &[Instruction::AttachSource],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const VOLLEY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 2,
            max: 2,
        }),
        &[Instruction::PermanentsDealPowerDamage {
            filters: &[BattlefieldFilter {
                kinds: 1,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: Some("Bear"),
                max_mana: u32::MAX,
            }],
            exclude_source: false,
        }],
    ),
    ..CardRules::EMPTY
};

fn priority(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    assert_eq!(game.actor(), Some(player));
}
fn resolve_one(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn select(game: &mut Game, card: CardId) {
    let action = Action::ChooseTarget {
        target: Target::Card(card),
    };
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}
fn equip(game: &mut Game, equipment: CardId, bearer: CardId) {
    let controller = game.object_view(equipment).controller;
    priority(game, controller);
    act(
        game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    select(game, bearer);
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
    resolve_one(game);
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(bearer))
    );
}
fn steal(game: &mut Game, player: Player, dealer: CardId) {
    priority(game, player);
    let spell = put(game, player, "Divination", Zone::Hand);
    cast(game, spell, Some(Target::Card(dealer)));
    settle(game);
}
fn damage(game: &mut Game, player: Player, victim: CardId) {
    priority(game, player);
    let spell = put(game, player, "Opt", Zone::Hand);
    announce(
        game,
        spell,
        &[Target::Player(player.other()), Target::Card(victim)],
    );
    resolve_one(game);
}

#[test]
fn the_damage_dealer_targets_equipment_of_either_controller_and_rechecks_its_attachment() {
    let gear = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &STEAL),
        (Card::from_name("Opt").unwrap(), &VOLLEY),
        (gear, &GEAR),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let dealer = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let mine = spawn(&mut game, p, gear, Zone::Battlefield);
    let theirs = spawn(&mut game, q, gear, Zone::Battlefield);
    let unattached = spawn(&mut game, q, gear, Zone::Battlefield);
    equip(&mut game, mine, dealer);
    equip(&mut game, theirs, dealer);
    let aura = put(&mut game, p, "Pacifism", Zone::Hand);
    priority(&mut game, p);
    cast(&mut game, aura, Some(Target::Card(dealer)));
    settle(&mut game);
    game.state.objects[dealer as usize].tapped = true;
    steal(&mut game, p, dealer);
    let stolen = game.object_view(dealer);
    assert_eq!(stolen.controller, p);
    assert!(!stolen.tapped);
    assert!(stolen.keywords.contains(Keywords::HASTE));
    damage(&mut game, p, victim);
    assert_eq!(game.state.players[q.index()].life, 18);
    assert_eq!(game.object_view(victim).damage, 2);
    let selectable: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::ChooseTarget { target } => Some(target),
            _ => None,
        })
        .collect();
    assert_eq!(selectable, [Target::Card(mine), Target::Card(theirs)]);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(aura),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(unattached),
        },
    );
    select(&mut game, theirs);
    assert_eq!(game.state.stack.len(), 1);
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.source.unwrap().object, game.object_ref(dealer));
    assert_eq!(packet.controller, p);
    assert_eq!(
        packet.event_object.as_ref().unwrap().facts,
        EventObjectFacts::DamageDealt { amount: 4 }
    );
    let mut moved = game.clone();
    equip(&mut moved, theirs, victim);
    let mut reattached = moved.clone();
    settle(&mut moved);
    assert_eq!(moved.object_view(theirs).zone, Zone::Battlefield);
    equip(&mut reattached, theirs, dealer);
    settle(&mut reattached);
    assert_eq!(reattached.object_view(theirs).zone, Zone::Graveyard);
    let mut bounced = game.clone();
    priority(&mut bounced, p);
    let bounce = put(&mut bounced, p, "Unsummon", Zone::Hand);
    cast(&mut bounced, bounce, Some(Target::Card(dealer)));
    settle(&mut bounced);
    assert_eq!(bounced.object_view(theirs).zone, Zone::Battlefield);
    assert!(bounced.object_view(theirs).attached_to.is_none());
    settle(&mut game);
    assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!(game.object_view(mine).zone, Zone::Battlefield);
}

#[test]
fn independent_grants_each_trigger_once_per_damage_event_and_expire_at_cleanup() {
    let gear = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &STEAL),
        (Card::from_name("Opt").unwrap(), &VOLLEY),
        (gear, &GEAR),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let dealer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Gigantosaurus", Zone::Battlefield);
    let first = spawn(&mut game, p, gear, Zone::Battlefield);
    let second = spawn(&mut game, p, gear, Zone::Battlefield);
    equip(&mut game, first, dealer);
    equip(&mut game, second, dealer);
    damage(&mut game, p, victim);
    assert!(game.state.stack.is_empty());
    for _ in 0..2 {
        steal(&mut game, p, dealer);
    }
    let mut expired = game.clone();
    expired.begin_step(Step::End);
    let turn = expired.state.turn;
    while expired.state.turn == turn || expired.state.step != Step::Main1 {
        act(&mut expired, Action::Pass);
    }
    assert!(expired.observe(p).temporary_abilities.is_empty());
    expired.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    damage(&mut expired, p, victim);
    assert!(expired.state.stack.is_empty());
    assert_eq!(expired.object_view(first).zone, Zone::Battlefield);
    damage(&mut game, p, victim);
    for target in [first, second] {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
        select(&mut game, target);
    }
    assert_eq!(game.state.stack.len(), 2);
    let origins: Vec<_> = game
        .state
        .stack
        .iter()
        .map(|item| item.attachment_trigger.as_ref().unwrap().origin.unwrap())
        .collect();
    assert_ne!(origins[0], origins[1]);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    damage(&mut game, p, victim);
    assert_eq!(game.state.pending, Pending::OrderTriggers { player: p });
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    assert!(game.state.stack.is_empty());
    assert_eq!(game.state.pending, Pending::Priority);
}
