use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const FLYING_EVASION: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeBlockedByCreaturesWithKeyword(Keywords::FLYING),
        ],
    }],
    ..CardRules::EMPTY
};

const BLOCK_PROHIBITION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::OPPOSING_CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: GroupDamagePlayers::None,
                    target_amount: 0,
                    exile_if_dies: None,
                },
            },
            Instruction::ProhibitBlocksThisTurn(PlayerSet::Opponent),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn source_blocker_keyword_uses_effective_abilities_and_applies_only_to_that_attacker() {
    let source = Card::from_name("Gingerbrute").unwrap();
    let _rules = fixture_rules::activate(&[(source, &FLYING_EVASION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let evasion = spawn(&mut game, player, source, Zone::Battlefield);
        let other = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let flyer = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
        let ground = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        assert!(!game.can_block_pair(flyer, evasion));
        assert!(game.can_block_pair(flyer, other));
        assert!(game.can_block_pair(ground, evasion));
        let saved = game.snapshot();

        let blank = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, blank, Some(Target::Card(flyer)));
        settle(&mut game);
        assert!(!game.keywords(flyer).contains(Keywords::FLYING));
        assert!(game.can_block_pair(flyer, evasion));

        game.restore(&saved).unwrap();
        let blank = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, blank, Some(Target::Card(evasion)));
        settle(&mut game);
        assert!(game.keywords(flyer).contains(Keywords::FLYING));
        assert!(game.can_block_pair(flyer, evasion));
    }
}

#[test]
fn turn_scoped_block_prohibition_includes_new_and_newly_controlled_creatures() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BLOCK_PROHIBITION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let damaged = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let transferred = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
        assert_eq!(game.state.objects[damaged as usize].damage, 1);
        assert_eq!(game.state.objects[transferred as usize].damage, 0);

        let entrant = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.record_control(game.object_ref(transferred), player.other(), None);
        for blocker in [damaged, entrant, transferred] {
            assert!(!game.can_block_pair(blocker, attacker));
        }
        let mut seats = [false; 2];
        seats[player.other().index()] = true;
        assert_eq!(game.observe(player).cannot_block_this_turn, Some(seats));
        assert_eq!(
            game.observe(player.other()).cannot_block_this_turn,
            Some(seats)
        );

        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        for _ in 0..8 {
            if game.state.pending == Pending::Blockers {
                break;
            }
            act(&mut game, Action::Pass);
        }
        assert_eq!(game.state.pending, Pending::Blockers);
        reject(
            &mut game,
            Action::Block {
                blocker: entrant,
                attacker,
            },
        );
        let saved = game.snapshot();
        let finish = Action::FinishBlockers;
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == finish)
            .unwrap();
        let mut branch = game.clone();
        branch
            .apply_index(player.other(), game.revision(), index)
            .unwrap();
        act(&mut game, finish);
        assert_eq!(game.snapshot(), branch.snapshot());
        branch.restore(&saved).unwrap();
        branch.finish_cleanup();
        assert_eq!(branch.observe(player).cannot_block_this_turn, None);
    }
}

const EXACT_BLOCK_LOCK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::prevent_blocking(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_block_lock_survives_blanking_and_source_departure_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &EXACT_BLOCK_LOCK)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        assert!(game.can_block_pair(blocker, attacker));
        cast(&mut game, spell, Some(Target::Card(blocker)));
        let source = game.object_ref(spell);
        settle(&mut game);
        game.move_object(spell, Zone::Exile);
        assert!(!game.can_block_pair(blocker, attacker));
        assert!(game.can_block_pair(other, attacker));
        assert!(!game.combat_restricted(blocker, true));

        let blank = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, blank, Some(Target::Card(blocker)));
        settle(&mut game);
        assert!(!game.can_block_pair(blocker, attacker));
        assert!(game.keywords(blocker).contains(Keywords::CANT_BLOCK));
        assert!(game.observe(player).keyword_effects.iter().any(|row| {
            row.recipient == game.object_ref(blocker)
                && row.origin == (KeywordEffectOrigin::Resolution { source })
                && row.keywords == Keywords::NONE
                && row.rules == Keywords::CANT_BLOCK
        }));

        let checkpoint = game.snapshot();
        let mut blinked = game.clone();
        blinked.move_object(blocker, Zone::Exile);
        blinked.move_object(blocker, Zone::Battlefield);
        assert!(blinked.can_block_pair(blocker, attacker));

        game.finish_cleanup();
        assert!(!game.combat_restricted(blocker, false));
        game.restore(&checkpoint).unwrap();
        assert!(!game.can_block_pair(blocker, attacker));
    }
}

#[test]
fn flying_only_blockers_check_live_keywords_and_ignore_hexproof() {
    const RULES: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ForbiddenBlocker(&[
                TargetPredicate::WithoutKeyword(Keywords::FLYING),
            ])],
        }],
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Gingerbrute").unwrap();
    let _rules = fixture_rules::activate(&[(source, &RULES)]);
    let mut game = scenario(Player::P0);
    let attacker = spawn(&mut game, Player::P0, source, Zone::Battlefield);
    let reach = put(&mut game, Player::P1, "Giant Spider", Zone::Battlefield);
    let flyer = put(&mut game, Player::P1, "Serra Angel", Zone::Battlefield);
    let proof = put(
        &mut game,
        Player::P1,
        "Wardscale Crocodile",
        Zone::Battlefield,
    );
    assert!(!game.can_block_pair(proof, attacker));
    assert!(!game.can_block_pair(reach, attacker));
    assert!(game.can_block_pair(flyer, attacker));
    let saved = game.snapshot();
    let blank = put(&mut game, Player::P0, "Witness Protection", Zone::Hand);
    cast(&mut game, blank, Some(Target::Card(flyer)));
    settle(&mut game);
    assert!(!game.can_block_pair(flyer, attacker));
    game.restore(&saved).unwrap();
    assert!(game.can_block_pair(flyer, attacker));
}

#[test]
fn multicolored_keyword_grant_tracks_live_color_control_and_ability_loss() {
    const RULES: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::ControlledMulticoloredCreatureKeywords(Keywords::FLYING),
            ],
        }],
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Gingerbrute").unwrap();
    let _rules = fixture_rules::activate(&[(source, &RULES)]);
    let mut game = scenario(Player::P0);
    let provider = spawn(&mut game, Player::P0, source, Zone::Battlefield);
    let ally = put(&mut game, Player::P0, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, Player::P1, "Hill Giant", Zone::Battlefield);
    assert!(!game.keywords(ally).contains(Keywords::FLYING));
    game.set_color_effects(&[ally, foe], 3, AnimationDuration::Permanent);
    assert!(game.keywords(ally).contains(Keywords::FLYING));
    assert!(!game.keywords(foe).contains(Keywords::FLYING));
    assert!(!game.can_block_pair(foe, ally));
    let saved = game.snapshot();
    game.record_control(game.object_ref(provider), Player::P1, None);
    assert!(!game.keywords(ally).contains(Keywords::FLYING));
    assert!(game.keywords(foe).contains(Keywords::FLYING));
    game.restore(&saved).unwrap();
    let blank = put(&mut game, Player::P0, "Witness Protection", Zone::Hand);
    cast(&mut game, blank, Some(Target::Card(provider)));
    settle(&mut game);
    assert!(!game.keywords(ally).contains(Keywords::FLYING));
    assert!(game.can_block_pair(foe, ally));
}
