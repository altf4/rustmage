//! Shared Core Set 2019 mechanics exercised with typed rules fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const EXACT_UNBLOCKABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[Instruction::CannotBeBlockedThisTurn(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};

const CONTROLLER_UNBLOCKABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ControlledCreaturesCannotBeBlockedThisTurn(
            PlayerSet::Controller,
        )],
    ),
    ..CardRules::EMPTY
};

const COLOR_EVASION: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(
            1 << 2,
        )],
    }],
    ..CardRules::EMPTY
};

const SUBTYPE_EVASION: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(
            "Spirit",
        )],
    }],
    ..CardRules::EMPTY
};

const EXACT_SUBTYPE_EVASION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::OnlyBlockedBySubtypeThisTurn {
            subject: Subject::Targets,
            subtype: "Spirit",
        }],
    ),
    ..CardRules::EMPTY
};

const ATTACHED_UNBLOCKABLE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedCreatureUnblockable],
    }],
    ..CardRules::EMPTY
};

#[test]
fn independent_blocking_restrictions_distinguish_exact_subjects_and_live_controller() {
    let exact = Card::from_name("Gird for Battle").unwrap();
    let continuous = Card::from_name("Root Snare").unwrap();
    let _rules = fixture_rules::activate(&[
        (exact, &EXACT_UNBLOCKABLE),
        (continuous, &CONTROLLER_UNBLOCKABLE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, exact, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(first), Target::Card(second)],
    );
    settle(&mut game);
    assert!(!game.can_block_pair(blocker, first));
    assert!(!game.can_block_pair(blocker, second));
    assert!(game.can_block_pair(blocker, other));

    let loss = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, loss, Some(Target::Card(first)));
    settle(&mut game);
    assert!(!game.can_block_pair(blocker, first));

    game.move_object(second, Zone::Exile);
    game.move_object(second, Zone::Battlefield);
    assert!(game.can_block_pair(blocker, second));

    let spell = spawn(&mut game, player, continuous, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(!game.can_block_pair(blocker, late));
    assert!(!game.can_block_pair(blocker, second));
    assert!(!game.can_block_pair(blocker, other));

    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    for attacker in [first, second, other, late] {
        assert!(game.can_block_pair(blocker, attacker));
    }
}

#[test]
fn source_evasion_reads_live_blocker_qualities_and_attachment_rules_come_from_the_aura() {
    let color = Card::from_name("Hill Giant").unwrap();
    let subtype = Card::from_name("Grizzly Bears").unwrap();
    let subtype_spell = Card::from_name("Titanic Growth").unwrap();
    let aura = Card::from_name("Oakenform").unwrap();
    let _rules = fixture_rules::activate(&[
        (color, &COLOR_EVASION),
        (subtype, &SUBTYPE_EVASION),
        (subtype_spell, &EXACT_SUBTYPE_EVASION),
        (aura, &ATTACHED_UNBLOCKABLE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let color_source = spawn(&mut game, player, color, Zone::Battlefield);
    let subtype_source = spawn(&mut game, player, subtype, Zone::Battlefield);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let black = put(
        &mut game,
        player.other(),
        "Pestilent Spirit",
        Zone::Battlefield,
    );
    let multicolor = put(
        &mut game,
        player.other(),
        "Basilica Bell-Haunt",
        Zone::Battlefield,
    );
    let white = put(
        &mut game,
        player.other(),
        "Forbidding Spirit",
        Zone::Battlefield,
    );
    let green = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert!(!game.can_block_pair(black, color_source));
    assert!(!game.can_block_pair(multicolor, color_source));
    assert!(game.can_block_pair(white, color_source));
    assert!(game.can_block_pair(green, color_source));
    assert!(game.can_block_pair(white, subtype_source));
    assert!(!game.can_block_pair(green, subtype_source));
    game.state.active = player.other();
    assert!(game.can_block_pair(subtype_source, green));
    game.state.active = player;

    let alteration = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, alteration, Some(Target::Card(color_source)));
    settle(&mut game);
    assert!(game.can_block_pair(black, color_source));

    let spell = spawn(&mut game, player, subtype_spell, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(recipient)));
    settle(&mut game);
    assert!(!game.can_block_pair(green, recipient));
    assert!(game.can_block_pair(white, recipient));

    let attachment = spawn(&mut game, player, aura, Zone::Hand);
    cast(&mut game, attachment, Some(Target::Card(recipient)));
    settle(&mut game);
    let alteration = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, alteration, Some(Target::Card(recipient)));
    settle(&mut game);
    assert!(!game.can_block_pair(white, recipient));
    game.move_object(attachment, Zone::Graveyard);
    assert!(game.can_block_pair(white, recipient));
    assert!(!game.can_block_pair(green, recipient));
}
