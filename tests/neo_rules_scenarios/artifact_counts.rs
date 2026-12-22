use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const fn permanents(kind: u16) -> StatValue {
    StatValue::Count(CountFilter {
        zone: CountZone::Battlefield,
        relation: 0,
        kind,
        exclude: 0,
        subtype: None,
        basic: false,
        other: false,
        cards_only: false,
    })
}
const CHECK_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 16 | 32,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            min: 0,
            max: 1,
        }),
        &[
            Instruction::Destroy,
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(permanents(16)),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::Stat(permanents(32)),
                minimum: 1,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn one_dual_typed_permanent_satisfies_both_checks_and_counts_only_once_in_the_union() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &CHECK_BOTH)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let enchantment = Card::from_name("Doubling Season").unwrap();
    let source = spawn(&mut game, p, enchantment, Zone::Battlefield);
    let exact = game.object_ref(source);
    game.apply_temporary_copy(
        exact,
        CopyRecipe::new(enchantment).with_exceptions(CopyExceptions {
            artifact: true,
            ..CopyExceptions::NONE
        }),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(game.stat_value(permanents(16 | 32), exact, p), 1);
    assert_eq!(game.stat_value(permanents(16), exact, p), 1);
    assert_eq!(game.stat_value(permanents(32), exact, p), 1);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    let mut untargeted = game.clone();
    announce(&mut untargeted, spell, &[]);
    settle(&mut untargeted);
    assert_eq!(untargeted.state.players[p.index()].life, 21);
    let mut destroy_last = game.clone();
    announce(&mut destroy_last, spell, &[Target::Card(source)]);
    settle(&mut destroy_last);
    assert_eq!(destroy_last.state.players[p.index()].life, 20);
    let target = put(&mut game, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    announce(&mut game, spell, &[Target::Card(target)]);
    game.move_object(target, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
}

const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const PROTOTYPE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(1),
                filter: SacrificeFilter {
                    kinds: 1 | 16,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: true,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
    }],
    ..CardRules::EMPTY
};
#[test]
fn mana_requires_the_source_and_a_distinct_eligible_tap_before_spell_payment() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Swiftfoot Boots").unwrap(), &PROTOTYPE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Gingerbrute", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let start = Action::AnnounceCast { card: spell };
    let mana = Action::AnnounceMana {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
        production: COLORLESS,
    };
    reject(&mut g, mana.clone());
    reject(&mut g, start.clone());
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[own as usize].summoning_sick = true;
    reject(&mut g, start.clone());
    let saved = g.snapshot();
    let idx = g.legal_actions().iter().position(|a| *a == mana).unwrap();
    let mut branch = g.clone();
    branch.apply_index(p, g.revision(), idx).unwrap();
    act(&mut g, mana);
    assert_eq!(g.snapshot(), branch.snapshot());
    for card in [source, rival] {
        let object = g.object_ref(card);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(own);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    assert!(g.object_view(own).tapped && g.object_view(source).tapped);
    act(&mut g, start);
    pay(&mut g);
    settle(&mut g);
    assert!(g.on_battlefield(spell));
    branch.restore(&saved).unwrap();
    assert!(!branch.object_view(own).tapped && !branch.object_view(source).tapped);
}
