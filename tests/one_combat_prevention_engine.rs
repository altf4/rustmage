use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TOKEN: Card = Card::from_catalogue_id(5328);
const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::PreventNextTargetCombatDamageToPlayersForTokens(TOKEN)],
    ),
    ..CardRules::EMPTY
};
const DOUBLE: ReplacementSpec = ReplacementSpec::DoubleCreatureDamage;
const DOUBLE_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn damage(game: &Game, source: CardId, target: Target, amount: i128, combat: bool) -> DamageEvent {
    DamageEvent {
        source: game.damage_source(source),
        target,
        amount,
        combat,
        preventable: true,
    }
}

fn install(game: &mut Game, player: Player, attacker: CardId) {
    let effect = put(game, player, "Shock", Zone::Hand);
    cast(game, effect, Some(Target::Card(attacker)));
    settle(game);
    assert_eq!(game.object_view(effect).zone, Zone::Graveyard);
}

fn hits(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    game.advance_replacements(true);
}

fn tokens(game: &Game, player: Player) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield && object.controller == player && object.card == TOKEN
        })
        .count()
}

#[test]
fn combat_prevention_counts_all_actual_packets_from_the_exact_source_and_then_expires() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHIELD)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let attacker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let other = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let defender = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        install(&mut game, player, attacker);
        let noncombat = damage(&game, attacker, Target::Player(player), 1, false);
        let combat_to_object = damage(&game, attacker, Target::Card(defender), 1, true);
        let unrelated = damage(&game, other, Target::Player(player), 1, true);
        hits(&mut game, &[noncombat, combat_to_object, unrelated]);
        assert_eq!(tokens(&game, player), 0);
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.objects[defender as usize].damage, 1);
        assert!(game.observe(player).chosen_source_shields.is_some());

        let first = damage(&game, attacker, Target::Player(player), 2, true);
        let second = damage(&game, attacker, Target::Player(opponent), 1, true);
        hits(&mut game, &[first, second]);
        assert_eq!(game.state.players[player.index()].life, 18);
        assert_eq!(game.state.players[opponent.index()].life, 20);
        assert_eq!(tokens(&game, player), 6);
        assert_eq!(tokens(&game, opponent), 0);
        assert!(game.observe(player).chosen_source_shields.is_none());
        hits(&mut game, &[first]);
        assert_eq!(game.state.players[player.index()].life, 16);

        game.give_priority();
        install(&mut game, player, attacker);
        game.move_object(attacker, Zone::Exile);
        game.move_object(attacker, Zone::Battlefield);
        let reentered = damage(&game, attacker, Target::Player(player), 2, true);
        hits(&mut game, &[reentered]);
        assert_eq!(game.state.players[player.index()].life, 14);
        assert_eq!(tokens(&game, player), 6);
        game.begin_step(Step::EndCombat);
        game.give_priority();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(game.observe(player).chosen_source_shields.is_none());
    }
}

#[test]
fn affected_player_orders_damage_changes_and_receipts_restore_with_raw_or_indexed_actions() {
    let enchantment = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &SHIELD), (enchantment, &DOUBLE_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    spawn(&mut game, player.other(), enchantment, Zone::Battlefield);
    install(&mut game, player, attacker);
    let event = damage(&game, attacker, Target::Player(player), 2, true);
    hits(&mut game, &[event]);
    let raw_actions = game.legal_actions();
    let (index, double) = raw_actions
        .iter()
        .enumerate()
        .find(|(_, action)| matches!(action, Action::ChooseReplacement { .. }))
        .unwrap();
    let saved = game.snapshot();
    let mut branch = game.clone();
    branch.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, double.clone());
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_eq!(tokens(&game, player), 4);
    assert_eq!(game.state.players[player.index()].life, 20);

    branch.restore(&saved).unwrap();
    choose(&mut branch, |action| {
        matches!(
            action,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::CombatSourceForTokens(_),
                ..
            }
        )
    });
    assert_eq!(tokens(&branch, player), 2);
    assert_eq!(branch.state.players[player.index()].life, 20);
}

#[test]
fn limited_recipient_prevention_tracks_incarnations_remaining_damage_and_expiry() {
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(3),
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &PREVENT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, p, "Shivan Dragon", Zone::Battlefield);
    let shield = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shield, Some(Target::Player(p)));
    settle(&mut game);
    let mut event = damage(&game, source, Target::Player(p), 2, false);
    event.preventable = false;
    hits(&mut game, &[event]);
    assert_eq!(game.state.players[0].life, 18);
    event.preventable = true;
    hits(&mut game, &[event]);
    assert_eq!(game.state.players[0].life, 18);
    assert!(matches!(
        game.observe(p).creature_damage_shields[0].scope,
        CreatureDamageShieldScope::NextDamage { remaining: 1, .. }
    ));
    let mut expired = game.clone();
    expired.begin_step(Step::Cleanup);
    expired.finish_cleanup();
    hits(&mut expired, &[event]);
    assert_eq!(expired.state.players[0].life, 16);
    let event = damage(&game, second, Target::Player(p), 3, true);
    hits(&mut game, &[event]);
    assert_eq!(game.state.players[0].life, 16);
    assert!(game.observe(p).creature_damage_shields.is_empty());
    game.give_priority();
    install(&mut game, p, target);
    game.move_object(target, Zone::Exile);
    game.move_object(target, Zone::Battlefield);
    let event = damage(&game, source, Target::Card(target), 2, true);
    hits(&mut game, &[event]);
    assert_eq!(game.object_view(target).damage, 2);
}
#[test]
fn a_limited_shield_can_be_split_after_tripling_both_simultaneous_hits() {
    const PREVENT: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Any),
            &[Instruction::PreventNextDamageToTarget {
                amount: AmountValue::Fixed(4),
            }],
        ),
        ..CardRules::EMPTY
    };
    fn replay(game: &mut Game, action: Action) {
        let actor = game.actor().unwrap();
        let menu = game.legal_actions();
        let index = menu
            .iter()
            .position(|a| *a == action)
            .unwrap_or_else(|| panic!("missing {action:?} in {menu:?}"));
        let before = game.snapshot();
        let mut branch = game.clone();
        branch.apply_index(actor, game.revision(), index).unwrap();
        act(game, action.clone());
        assert_eq!(branch.snapshot(), game.snapshot());
        branch.restore(&before).unwrap();
        assert_eq!(branch.legal_actions(), menu);
        act(&mut branch, action);
        assert_eq!(branch.snapshot(), game.snapshot());
    }
    fn select(game: &mut Game, p: Player, source: CardId, amount: i128) {
        assert_eq!(game.actor(), Some(p));
        let view = game
            .observe(p)
            .replacement_choice
            .expect("choose the next simultaneous hit");
        let rows = view.damage_event_order;
        assert_eq!(
            rows.len(),
            2,
            "both damage sources must remain available until the shield is allocated"
        );
        let menu = game.legal_actions();
        for row in &rows {
            assert!(menu.contains(&Action::ChooseDamageEvent { index: row.index }));
        }
        let hit = rows
            .iter()
            .find(|r| r.event.source.object == source)
            .unwrap();
        assert_eq!(hit.event.amount, amount);
        replay(game, Action::ChooseDamageEvent { index: hit.index });
    }

    let _rules = fixture_rules::activate(&[(Card::Shock, &PREVENT)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut game = scenario(p);
    let vampire = put(&mut game, opponent, "Vampire Nighthawk", Zone::Battlefield);
    let plain = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut game, opponent, "Fiery Emancipation", Zone::Battlefield);
    let shield = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shield, Some(Target::Player(p)));
    settle(&mut game);
    let events = [vampire, plain].map(|id| damage(&game, id, Target::Player(p), 1, true));
    hits(&mut game, &events);

    for id in [vampire, plain] {
        select(&mut game, p, id, 1);
        let choices = game.legal_actions();
        assert!(choices.iter().any(|a| matches!(
            a,
            Action::ChooseDamagePrevention {
                prevention: DamagePreventionKind::RecipientThisTurn { amount: 1, .. },
                ..
            }
        )));
        let triple = choices
            .into_iter()
            .find(|a| matches!(a,Action::ChooseReplacement{source,..} if source.card==enchantment))
            .unwrap();
        replay(&mut game, triple);
        assert_eq!(game.state.players[p.index()].life, 20);
        assert_eq!(game.state.players[opponent.index()].life, 20);
    }
    select(&mut game, p, vampire, 3);
    let view = game.observe(p).replacement_choice.unwrap();
    assert_eq!(view.damage.unwrap().amount, 3);
    let mut amounts = Vec::new();
    let menu = game.legal_actions();
    for shield in view.damage_preventions {
        let DamagePreventionKind::RecipientThisTurn { amount, .. } = shield.kind else {
            panic!("unexpected shield")
        };
        assert!(menu.contains(&Action::ChooseDamagePrevention {
            source: shield.source,
            prevention: shield.kind
        }));
        amounts.push(amount);
    }
    amounts.sort_unstable();
    assert_eq!(amounts, [1, 2, 3]);
    let mut split = None;
    for action in menu {
        if let Action::ChooseDamagePrevention {
            source,
            prevention: DamagePreventionKind::RecipientThisTurn { id, amount: 2 },
        } = action
        {
            for amount in [0, 4] {
                reject(
                    &mut game,
                    Action::ChooseDamagePrevention {
                        source,
                        prevention: DamagePreventionKind::RecipientThisTurn { id, amount },
                    },
                );
            }
            split = Some(action);
        }
    }
    replay(&mut game, split.unwrap());
    assert_eq!(game.state.players[p.index()].life, 18);
    assert_eq!(game.state.players[opponent.index()].life, 21);
    assert!(game.observe(p).creature_damage_shields.is_empty());
}
