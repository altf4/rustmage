use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NoncreatureSpellTax(1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn noncreature_tax_reaches_both_controllers_and_stacks_with_independent_sources() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &TAX)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let own = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let other = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        let creature = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        assert_eq!(g.spell_generic_tax(p, creature, Card::GrizzlyBears), 0);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 3];
        reject(&mut g, Action::AnnounceCast { card: spell });
        g.move_object(other, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(
            &mut g,
            Action::PayCosts {
                payment: [0, 1, 0, 0, 0, 2],
            },
        );
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 1, 0, 0, 0, 3],
            },
        );
        settle(&mut g);
        assert_eq!(g.object_view(own).zone, Zone::Battlefield);
    }
}
const REDUCE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ReduceMaximumHandSize(3)]),
    ..CardRules::EMPTY
};
const FIXED: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSize(5)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn hand_reductions_apply_after_the_latest_available_setter_and_survive_its_departure() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &REDUCE), (bow, &FIXED)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let reduce = |g: &mut Game| {
        let spell = spawn(g, p, Card::Divination, Zone::Hand);
        cast(g, spell, None);
        settle(g);
    };
    reduce(&mut g);
    assert_eq!(g.maximum_hand_size(p), Some(4));
    let fixed = spawn(&mut g, p, bow, Zone::Battlefield);
    assert_eq!(g.maximum_hand_size(p), Some(5));
    reduce(&mut g);
    assert_eq!(g.maximum_hand_size(p), Some(2));
    let snapshot = g.snapshot();
    g.move_object(fixed, Zone::Hand);
    assert_eq!(g.maximum_hand_size(p), Some(1));
    g.restore(&snapshot).unwrap();
    assert_eq!(g.maximum_hand_size(p), Some(2));
    g.grant_no_maximum_hand_size_until_next_turn(p);
    reduce(&mut g);
    assert_eq!(g.maximum_hand_size(p), None);
    g.expire_next_turn_hand_size(p);
    assert_eq!(g.maximum_hand_size(p), Some(0));
    assert_eq!(g.maximum_hand_size(p.other()), Some(7));
    assert_eq!(
        g.observe(p).hand_size_timeline,
        g.observe(p.other()).hand_size_timeline
    );
}

const ZOMBIE: Card = Card::from_catalogue_id(5290);
const STITCH: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    tokens: Some(false),
                    ..SacrificeFilter::OTHER_CREATURE
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokenSizedFromSacrificedToughness { token: ZOMBIE }],
    }],
    ..CardRules::EMPTY
};
#[test]
fn created_zombie_uses_sacrificed_creature_toughness_at_payment_after_the_source_leaves() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &STITCH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let victim = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    g.add_counter(victim, CounterKind::PlusOne, 3);
    let old = g.object_ref(victim);
    let own = g.object_ref(source);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut g, Action::ChooseAdditionalCost { object: own });
    act(&mut g, Action::ChooseAdditionalCost { object: old });
    pay(&mut g);
    assert_eq!(
        g.state
            .stack
            .last()
            .unwrap()
            .sacrificed_toughness
            .as_deref(),
        Some(&4)
    );
    let mut signed = g.clone();
    // A signed frozen value can survive a copied ability or mana-payment subaction
    // even though a negative-toughness creature cannot survive priority.
    signed.state.stack.last_mut().unwrap().sacrificed_toughness = Some(Box::new(-1));
    for _ in 0..2 {
        put(&mut signed, p, "Death Baron", Zone::Battlefield);
    }
    signed.move_object(source, Zone::Hand);
    let snapshot = signed.snapshot();
    signed.restore(&snapshot).unwrap();
    settle(&mut signed);
    let saved = signed
        .state
        .objects
        .iter()
        .position(|object| object.is_token() && object.zone == Zone::Battlefield)
        .unwrap() as CardId;
    assert_eq!(stats(&signed, saved), (1, 1));
    g.move_object(source, Zone::Hand);
    settle(&mut g);
    let token = g
        .state
        .objects
        .iter()
        .position(|object| object.is_token() && object.zone == Zone::Battlefield)
        .unwrap() as CardId;
    assert_eq!(stats(&g, token), (4, 4));
}

#[test]
fn unrelated_noncreature_tax_providers_do_not_multiply_creature_cast_pricing() {
    let caster = Player::P0;
    let wingmare = Card::from_name("Vryn Wingmare").unwrap();
    let creature = Card::HillGiant;
    let mut runs = Vec::new();
    for (providers, proposals) in [(8, 8), (8, 48), (48, 8), (48, 48)] {
        let mut game = scenario(caster);
        for i in 0..providers {
            let controller = if i % 2 == 0 { caster } else { caster.other() };
            spawn(&mut game, controller, wingmare, Zone::Battlefield);
        }
        let spells = (0..proposals)
            .map(|_| Action::AnnounceCast {
                card: spawn(&mut game, caster, creature, Zone::Hand),
            })
            .collect::<Vec<_>>();
        game.state.players[caster.index()].mana = [0, 0, 0, 1, 0, 3];
        Game::take_static_spell_tax_rows();
        let actions = game.legal_actions();
        let payable = Game::take_static_spell_tax_rows();
        assert!(spells.iter().all(|action| actions.contains(action)));

        game.state.players[caster.index()].mana[5] -= 1;
        Game::take_static_spell_tax_rows();
        let actions = game.legal_actions();
        let unaffordable = Game::take_static_spell_tax_rows();
        assert!(spells.iter().all(|action| !actions.contains(action)));
        runs.push((providers, proposals, payable, unaffordable));
    }
    eprintln!("spell tax rows (providers, proposals, payable, unaffordable) = {runs:?}");
    for (providers, proposals, payable, unaffordable) in runs {
        assert!(
            payable.max(unaffordable) <= 3 * providers + 5 * proposals + 24,
            "{providers} tax providers and {proposals} offers: {payable} payable and {unaffordable} unaffordable rows",
        );
    }
}

#[test]
fn stacked_spell_tax_thresholds_start_at_the_announced_mana_value() {
    const THRESHOLDS: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OpponentNoncreatureSpellTax(1),
                StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue {
                    minimum: 4,
                    generic: 2,
                },
                StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue {
                    minimum: 4,
                    generic: 3,
                },
                StaticAbilityFragment::OpponentNoncreatureSpellTaxAtManaValue {
                    minimum: 6,
                    generic: 4,
                },
            ],
        }],
        ..CardRules::EMPTY
    };
    let caster = Player::P0;
    let provider = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(provider, &THRESHOLDS)]);
    for (generic, maximum) in [(7, 1), (8, 2), (13, 3), (14, 4)] {
        let mut game = scenario(caster);
        spawn(&mut game, caster.other(), provider, Zone::Battlefield);
        spawn(&mut game, caster, provider, Zone::Battlefield);
        let spell = put(&mut game, caster, "Exsanguinate", Zone::Hand);
        game.state.players[caster.index()].mana = [0, 0, 2, 0, 0, generic];
        act(&mut game, Action::AnnounceCast { card: spell });
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 0,
                maximum
            }],
        );
        reject(&mut game, Action::ChooseX { value: maximum + 1 });
        act(&mut game, Action::ChooseX { value: maximum });
        pay(&mut game);
        assert_eq!(game.state.stack[0].mana_value(), u64::from(maximum) + 2);
        settle(&mut game);
        assert_eq!(
            game.state.players[caster.index()].life,
            20 + i128::from(maximum)
        );
    }
}
