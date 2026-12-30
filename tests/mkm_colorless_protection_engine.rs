use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROTECTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[
            Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[Keywords::PROTECTION_COLORLESS, Keywords::PROTECTION_RED],
            },
            Instruction::PutCountersOnTargetKinds {
                kinds: 1,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

const COLORLESS_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::damage(2)],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn chosen_colorless_protection_checks_sources_and_detaches_equipment() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Opt").unwrap(), &PROTECTION),
        (
            Card::from_name("Fountainport Bell").unwrap(),
            &COLORLESS_DAMAGE,
        ),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let equipment = put(&mut game, p, "Short Bow", Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(creature)));
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    pass_pair(&mut game);
    assert!(matches!(game.state.pending, Pending::KeywordChoice { .. }));
    // Cloning the decision on a private branch must reserve the eligible rows.
    Game::limit_next_legality_check(0);
    assert!(game.check_work(|| game.state.pending.clone()).is_none());
    reject(&mut game, Action::ChooseKeyword { index: 2 });
    act(&mut game, Action::ChooseKeyword { index: 0 });
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(equipment).attached_to, None);
    assert!(
        game.keywords(creature)
            .contains(Keywords::PROTECTION_COLORLESS)
    );

    let colorless = put(&mut game, p, "Fountainport Bell", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: colorless });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);

    let colored = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, colored, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).damage, 2);
}

#[test]
fn colorless_protection_checks_blockers_and_uses_damage_source_lki() {
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let colorless = put(&mut game, p.other(), "Gingerbrute", Zone::Battlefield);
    let colored = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.grant_keyword_effects(
        &[creature],
        game.object_ref(creature),
        Keywords::PROTECTION_COLORLESS,
    );
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: creature });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: colorless,
            attacker: creature,
        },
    );
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: colored,
        attacker: creature
    }));

    let source = game.damage_source(colorless);
    game.move_object(colorless, Zone::Graveyard);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Card(creature),
        amount: 2,
        combat: false,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    assert_eq!(game.object_view(creature).damage, 0);
}

const INSTANT_PROTECTION: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFrom(
            ProtectionQuality::Instants,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn protection_from_instants_excludes_instants_but_allows_sorcery_targets() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &INSTANT_PROTECTION)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let protected = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let strangle = put(&mut game, p, "Strangle", Zone::Hand);

    act(&mut game, Action::AnnounceCast { card: shock });
    let target = Action::ChooseTarget {
        target: Target::Card(protected),
    };
    assert!(!game.legal_actions().contains(&target));
    reject(&mut game, target.clone());
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);

    act(&mut game, Action::AnnounceCast { card: strangle });
    let index = game
        .legal_action_space()
        .choices
        .iter()
        .position(|action| *action == target);
    let mut indexed = game.clone();
    indexed
        .apply_index(
            p,
            game.revision(),
            index.expect("a sorcery can target the creature"),
        )
        .unwrap();
    act(&mut game, target);
    pay(&mut game);
    pay(&mut indexed);
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.object_view(protected).damage, 3);
    assert_eq!(
        game.object_view(protected).damage,
        indexed.object_view(protected).damage
    );
}
