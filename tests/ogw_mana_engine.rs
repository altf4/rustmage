//! OGW spell, permanent and symbol restrictions across announcement and payment.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

use crate::iko::branch;

const P: Player = Player::P0;
const ZERO: Mana = [0; 6];
const U: Mana = [0, 1, 0, 0, 0, 0];
const C: Mana = [0, 0, 0, 0, 0, 1];
const CC: Mana = [0, 0, 0, 0, 0, 2];
const ONE_C: ManaCost = ManaCost {
    generic: 1,
    colored: C,
};
const ONE: ManaCost = ManaCost {
    generic: 1,
    colored: ZERO,
};
const GENERIC_ABILITY: ActivatedAbility =
    ActivatedAbility::untargeted(ActivationCost::mana(ONE), &[Instruction::gain_life(1)]);
const DEVOID: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[GENERIC_ABILITY],
    extras: &CardExtras {
        devoid: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PERMANENT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        GENERIC_ABILITY,
        ActivatedAbility::untargeted(ActivationCost::mana(ONE_C), &[Instruction::gain_life(3)]),
        ActivatedAbility {
            origin: ActivationOrigin::Hand,
            ..GENERIC_ABILITY
        },
    ],
    ..CardRules::EMPTY
};
const CROSSROADS: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 1,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::DevoidSpell),
            })],
        ),
    ],
    ..CardRules::EMPTY
};
const DRONE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::colorless(1),
            quality: &ManaQuality::restricted(
                ManaRestriction::ColorlessSpellOrPermanentActivationOrColorlessCost,
            ),
        },
    )])],
    ..DEVOID
};
const WALKERS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpendAnyColorForSpellKinds(
            PLANESWALKER_KIND,
        )],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn mana(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        production,
        payment: ZERO,
        counter_payment: Counters::default(),
    }
}

#[test]
fn only_devoid_pays_with_the_colored_route_and_the_source_can_leave() {
    let _rules = fixture_rules::activate(&[
        (named("Evolving Wilds"), &CROSSROADS),
        (named("Spectral Sailor"), &DEVOID),
    ]);
    let mut g = scenario(P);
    g.state.players[0].mana = ZERO;
    let land = put(&mut g, P, "Evolving Wilds", Zone::Battlefield);
    let spell = put(&mut g, P, "Spectral Sailor", Zone::Hand);
    let opt = put(&mut g, P, "Opt", Zone::Hand);
    let artifact = put(&mut g, P, "Candy Trail", Zone::Hand);
    let definition = named("Spectral Sailor");
    assert!(definition.has_devoid());
    assert_eq!(definition.colors(), 0);
    assert_eq!(definition.color_identity(), 2);
    assert_eq!(definition.cost(), (U, 0));
    reject(&mut g, Action::AnnounceCast { card: opt });
    reject(&mut g, mana(land, 1, C));

    let mut plain = g.clone();
    act(&mut plain, mana(land, 0, C));
    assert_eq!(plain.state.players[0].life, 20);
    assert_eq!(plain.available_mana(P, mana_lots::Purpose::Other), C);
    reject(&mut plain, Action::AnnounceCast { card: spell });

    let mut projected = g.clone();
    branch(&mut projected, Action::AnnounceCast { card: spell });
    act(&mut projected, mana(land, 1, U));
    pay(&mut projected);
    assert_eq!(projected.object_view(spell).colors, 0);
    assert_eq!(projected.state.players[0].life, 19);

    branch(&mut g, mana(land, 1, U));
    assert!(g.object_view(land).tapped);
    assert_eq!(
        g.observe(P).mana_lots[0].restriction,
        ManaRestrictionView::DevoidSpell
    );
    g.move_object(land, Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: opt });
    reject(&mut g, Action::AnnounceCast { card: artifact });
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.object_view(spell).colors, 0);
    assert_eq!(g.state.players[0].mana, ZERO);
    g.set_color_effects(&[spell], colors::RED, AnimationDuration::EndOfTurn);
    assert_eq!(g.object_view(spell).colors, colors::RED);
    assert!(definition.has_devoid());
}

#[test]
fn drone_uses_effective_permanent_color_and_never_treats_a_hand_card_as_a_permanent() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DRONE),
        (named("Candy Trail"), &PERMANENT),
        (named("Spectral Sailor"), &DEVOID),
    ]);
    let mut g = scenario(P);
    let producer = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let on_field = put(&mut g, P, "Candy Trail", Zone::Battlefield);
    let in_hand = put(&mut g, P, "Candy Trail", Zone::Hand);
    let devoid = put(&mut g, P, "Spectral Sailor", Zone::Battlefield);
    g.state.players[0].mana = ZERO;
    reject(&mut g, activate(in_hand, 2));
    assert!(g.legal_actions().contains(&activate(on_field, 0)));
    assert!(g.legal_actions().contains(&activate(devoid, 0)));
    let mut castable = g.clone();
    act(&mut castable, Action::AnnounceCast { card: in_hand });
    act(&mut castable, mana(producer, 0, C));
    pay(&mut castable);
    settle(&mut castable);
    assert!(castable.on_battlefield(in_hand));

    branch(&mut g, mana(producer, 0, C));
    assert_eq!(g.available_mana(P, mana_lots::Purpose::Other), ZERO);
    assert_eq!(
        g.observe(P).mana_lots[0].restriction,
        ManaRestrictionView::ColorlessSpellOrPermanentActivationOrColorlessCost
    );
    reject(&mut g, activate(in_hand, 2));
    g.set_color_effects(&[on_field], colors::GREEN, AnimationDuration::EndOfTurn);
    reject(&mut g, activate(on_field, 0));
    branch(&mut g, activate(devoid, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn a_price_with_colorless_allows_the_entire_payment_and_keeps_lot_choices_replayable() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DRONE),
        (named("Omen of the Sea"), &PERMANENT),
    ]);
    let mut g = scenario(P);
    let receiver = put(&mut g, P, "Omen of the Sea", Zone::Battlefield);
    g.state.players[0].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut g, activate(receiver, 1));
    g.state.players[0].mana = ZERO;
    let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    reject(&mut g, activate(receiver, 0));
    branch(&mut g, activate(receiver, 1));
    act(&mut g, mana(a, 0, C));
    act(&mut g, mana(b, 0, C));
    let domain = g.mana_payment_domain().unwrap();
    assert_eq!(domain.required, C);
    assert_eq!(domain.available, CC);
    let mut mixed = g.clone();
    g.add_mana(P, C);
    branch(&mut g, Action::PayCosts { payment: CC });
    let range = g.mana_lot_spend_range().unwrap();
    assert!(range.contains(1) && range.contains(2));
    reject(&mut g, Action::ChooseManaLotSpend { amount: 0 });
    branch(&mut g, Action::ChooseManaLotSpend { amount: 2 });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
    assert_eq!(g.available_mana(P, mana_lots::Purpose::Other), C);
    pay(&mut mixed);
    settle(&mut mixed);
    assert_eq!(mixed.state.players[0].mana, ZERO);
}

#[test]
fn resolution_costs_use_the_price_and_never_the_color_of_the_ability() {
    const PAYMENTS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::may_pay(&[ResolutionCost::mana(ONE)], 1),
                Instruction::gain_life(5),
                Instruction::may_pay(&[ResolutionCost::mana(ONE_C)], 1),
                Instruction::gain_life(3),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &DRONE), (named("Opt"), &PAYMENTS)]);
    let mut g = scenario(P);
    g.state.players[0].mana = U;
    let spell = put(&mut g, P, "Opt", Zone::Hand);
    let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, mana(a, 0, C));
    reject(&mut g, Action::PayResolutionMana { payment: C });
    act(&mut g, Action::DeclineResolutionMana);
    act(&mut g, mana(b, 0, C));
    branch(&mut g, Action::PayResolutionMana { payment: CC });
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 23);
    assert_eq!(g.state.players[0].mana, ZERO);
}

#[test]
fn as_any_color_is_live_for_controlled_planeswalker_casts_and_preserves_colorless_symbols() {
    const ALTERNATIVE: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            cost_alternatives: &[ONE_C],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Omen of the Sea"), &WALKERS),
        (named("Teferi, Temporal Pilgrim"), &ALTERNATIVE),
    ]);
    let mut g = scenario(P);
    let walker = put(&mut g, P, "Jace, Wielder of Mysteries", Zone::Hand);
    let alternative = put(&mut g, P, "Teferi, Temporal Pilgrim", Zone::Hand);
    let instant = put(&mut g, P, "Opt", Zone::Hand);
    let payment = [0, 0, 0, 0, 0, 4];
    g.state.players[0].mana = payment;
    reject(&mut g, Action::AnnounceCast { card: walker });
    let source = put(&mut g, P, "Omen of the Sea", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: instant });
    let mut gone = g.clone();
    gone.move_object(source, Zone::Graveyard);
    reject(&mut gone, Action::AnnounceCast { card: walker });
    let mut other = g.clone();
    other.change_controller(other.object_ref(source), P.other());
    reject(&mut other, Action::AnnounceCast { card: walker });
    let mut ordinary = g.clone();
    branch(&mut ordinary, Action::AnnounceCast { card: walker });
    branch(&mut ordinary, Action::PayCosts { payment });
    assert_eq!(
        ordinary.state.stack.last().unwrap().cast.unwrap().payment,
        payment
    );

    g.state.players[0].mana = [2, 0, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: alternative });
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, Action::AnnounceCast { card: alternative });
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
    assert_eq!(g.mana_payment_domain().unwrap().required, C);
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, ZERO);
}

#[test]
fn once_per_turn_life_mana_needs_no_tap_and_land_bonus_uses_the_actual_type() {
    const ONE_USE: CardRules = CardRules {
        effect: Effect::Creature(3, 5),
        activated: &[ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    life: 1,
                    ..ActivationCost::ZERO
                },
                &[Instruction::AddMana(ManaProduction::colorless(1))],
            )
        }],
        ..DEVOID
    };
    const BONUS: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledLandProducedTypeTapManaBonus],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Evolving Wilds"), &CROSSROADS),
        (Card::GrizzlyBears, &ONE_USE),
        (named("Omen of the Sea"), &BONUS),
    ]);
    let mut g = scenario(P);
    g.state.players[0].mana = ZERO;
    let creature = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[creature as usize].summoning_sick = true;
    g.state.objects[creature as usize].tapped = true;
    let artifact = put(&mut g, P, "Gingerbrute", Zone::Hand);
    let two = put(&mut g, P, "Swiftfoot Boots", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: two });
    branch(&mut g, Action::AnnounceCast { card: artifact });
    act(&mut g, mana(creature, 0, C));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    reject(&mut g, mana(creature, 0, C));
    put(&mut g, P, "Omen of the Sea", Zone::Battlefield);
    let land = put(&mut g, P, "Evolving Wilds", Zone::Battlefield);
    let mut blue = g.clone();
    act(&mut g, mana(land, 0, C));
    assert_eq!(g.available_mana(P, mana_lots::Purpose::Other), CC);
    act(&mut blue, mana(land, 1, U));
    assert_eq!(blue.state.players[0].mana, [0, 2, 0, 0, 0, 0]);
    assert_eq!(blue.available_mana(P, mana_lots::Purpose::Other), U);
}

#[test]
fn colorless_lot_eligibility_is_shared_across_payment_splits() {
    const COST: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost {
                generic: 64,
                colored: C,
            }),
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    const PRODUCTION: ManaProduction = ManaProduction::Tagged {
        production: &ManaProduction::colorless(1),
        quality: &ManaQuality::restricted(
            ManaRestriction::ColorlessSpellOrPermanentActivationOrColorlessCost,
        ),
    };
    let _scope = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DRONE),
        (named("Omen of the Sea"), &COST),
    ]);
    for sources in [1, 96] {
        let mut g = scenario(P);
        g.state.players[0].mana = [64, 64, 0, 0, 0, 0];
        let receiver = put(&mut g, P, "Omen of the Sea", Zone::Battlefield);
        for _ in 0..sources {
            let producer = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            let quality = mana_lots::quality_from_world(&g, PRODUCTION, producer);
            g.add_quality_mana(P, C, quality);
        }
        assert_eq!(g.mana_lots(P).len(), sources);
        act(&mut g, activate(receiver, 0));
        let mut pool = None;
        Game::limit_next_legality_check(32 * (sources + 65));
        let payments = g.check_work(|| {
            (0..=64).all(|white| {
                let action = Action::PayCosts {
                    payment: [white, 64 - white, 0, 0, 0, 1],
                };
                g.mana_action_payable(&action, &mut pool)
            })
        });
        assert_eq!(payments, Some(true), "{sources} lots for 65 splits");
    }
}
