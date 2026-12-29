//! Focused resolution-time and batched-recipient proofs for Amonkhet.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_entrant_trigger_target(game: &mut Game, id: CardId) {
    let target = Action::ChooseTarget {
        target: Target::Card(id),
    };
    for _ in 0..6 {
        let actions = game.legal_actions();
        if actions.contains(&target) {
            act(game, target);
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(game, Action::FinishTargets);
            }
            return;
        }
        if let Some(trigger) = actions
            .into_iter()
            .find(|action| matches!(action, Action::PutTrigger { .. }))
        {
            act(game, trigger);
        } else {
            act(game, Action::Pass);
        }
    }
    panic!("missing entry-trigger target in {:?}", game.state.pending);
}

#[test]
fn cartouche_offers_the_fight_only_if_the_exact_enchanted_creature_can_fight() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let host = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let opponent_creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let cartouche = put(&mut game, player, "Cartouche of Strength", Zone::Hand);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    let disenchant = put(&mut game, opponent, "Disenchant", Zone::Hand);
    cast(&mut game, cartouche, Some(Target::Card(host)));
    choose_entrant_trigger_target(&mut game, opponent_creature);

    for destroy_host in [true, false] {
        let mut branch = game.clone();
        if branch.actor() != Some(opponent) {
            act(&mut branch, Action::Pass);
        }
        let (response, permanent) = if destroy_host {
            (shock, host)
        } else {
            (disenchant, cartouche)
        };
        cast(&mut branch, response, Some(Target::Card(permanent)));
        pass_pair(&mut branch);
        assert_eq!(branch.object_view(permanent).zone, Zone::Graveyard);
        assert!(branch.on_battlefield(opponent_creature));
        pass_pair(&mut branch);

        if destroy_host {
            assert_eq!(branch.state.pending, Pending::Priority);
            assert!(branch.state.stack.is_empty());
            assert_eq!(branch.object_view(opponent_creature).damage, 0);
        } else {
            act(&mut branch, Action::ChooseOptional { accept: true });
            settle(&mut branch);
            assert_eq!(branch.object_view(opponent_creature).damage, 1);
            assert_eq!(branch.object_view(host).zone, Zone::Graveyard);
        }
    }
}

const FLYING_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[TargetPredicate::Keyword(Keywords::FLYING)],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::None,
                target_amount: 0,
            },
        }],
    ),
    ..CardRules::EMPTY
};
const GROUND_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::Matching(&[BattlefieldFilter {
                without: Keywords::FLYING,
                ..BattlefieldFilter::CREATURE
            }]),
            predicates: &[],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(1),
                players: GroupDamagePlayers::None,
                target_amount: 0,
            },
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn damaging_flying_or_ground_creatures_shares_the_live_ability_world() {
    let spell = Card::from_name("Shock").unwrap();
    let player = Player::P0;
    for (rules, hits_flyers) in [(&FLYING_DAMAGE, true), (&GROUND_DAMAGE, false)] {
        let _rules = fixture_rules::activate(&[(spell, rules)]);
        for width in [16, 64] {
            let mut game = scenario(player);
            let blanked = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
            let flyers: Vec<_> = (0..width)
                .map(|_| {
                    put(
                        &mut game,
                        player.other(),
                        "Shivan Dragon",
                        Zone::Battlefield,
                    )
                })
                .collect();
            let ground: Vec<_> = (0..width)
                .map(|_| put(&mut game, player.other(), "Hill Giant", Zone::Battlefield))
                .collect();
            let splendor = put(&mut game, player, "Overwhelming Splendor", Zone::Hand);
            cast(&mut game, splendor, Some(Target::Player(player)));
            settle(&mut game);
            assert!(
                !game
                    .object_view(blanked)
                    .keywords
                    .contains(Keywords::FLYING)
            );
            assert!(
                game.object_view(flyers[0])
                    .keywords
                    .contains(Keywords::FLYING)
            );
            let damage_spell = spawn(&mut game, player, spell, Zone::Hand);
            cast(&mut game, damage_spell, None);
            act(&mut game, Action::Pass);
            Game::take_enchanted_player_layer_rows();
            act(&mut game, Action::Pass);
            let visits = Game::take_enchanted_player_layer_rows();

            for id in flyers {
                assert_eq!(game.object_view(id).damage, i128::from(hits_flyers));
            }
            for id in ground {
                assert_eq!(game.object_view(id).damage, i128::from(!hits_flyers));
            }
            assert_eq!(game.on_battlefield(blanked), hits_flyers);
            assert!(
                (1..=24 * game.state.objects.len()).contains(&visits),
                "damage selector flying={hits_flyers}, width={width} inspected {visits} layer rows"
            );
        }
    }
}

const DEFERMENT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::AttackedOrBlockedThisTurn,
                skip: 2,
            },
            Instruction::May { skip: 1 },
            Instruction::BlinkUntilEndStep { under_owner: true },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn vizier_checks_declared_combat_on_resolution_and_returns_the_exact_card_to_its_owner() {
    let fixture = Card::from_name("Inspiring Cleric").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &DEFERMENT)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = put(&mut game, opponent, "Fervent Champion", Zone::Battlefield);
    game.change_controller(game.object_ref(attacker), player);
    let blocker = put(&mut game, opponent, "Wall of Mist", Zone::Battlefield);
    let idle = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blink = put(&mut game, player, "Cloudshift", Zone::Hand);
    let source = spawn(&mut game, player, fixture, Zone::Hand);
    let plains = [0, 1, 2, 3].map(|_| put(&mut game, player, "Plains", Zone::Battlefield));

    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    for _ in 0..12 {
        if game.state.step == Step::Main2 {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::Main2);

    for (target, blink_first, qualifies) in [
        (attacker, false, true),
        (blocker, false, true),
        (idle, false, false),
        (attacker, true, false),
    ] {
        let mut branch = game.clone();
        for card in plains {
            act(&mut branch, Action::TapMana { card });
        }
        if blink_first {
            let old = branch.object_ref(target);
            cast(&mut branch, blink, Some(Target::Card(target)));
            settle(&mut branch);
            assert_ne!(branch.object_ref(target), old);
        }
        cast(&mut branch, source, None);
        choose_entrant_trigger_target(&mut branch, target);
        pass_pair(&mut branch);
        if qualifies {
            act(&mut branch, Action::ChooseOptional { accept: true });
            assert_eq!(branch.object_view(target).zone, Zone::Exile);
            for _ in 0..10 {
                if branch.on_battlefield(target) {
                    break;
                }
                act(&mut branch, Action::Pass);
            }
            assert_eq!(branch.state.step, Step::End);
            assert!(branch.on_battlefield(target));
            assert_eq!(branch.object_view(target).controller, opponent);
        } else {
            assert_eq!(branch.state.pending, Pending::Priority);
            assert!(branch.state.stack.is_empty());
            assert!(branch.on_battlefield(target));
        }
    }
}
