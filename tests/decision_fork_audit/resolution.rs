use super::*;
use Instruction::*;
use rustmage_core::PermanentType;

pub(super) fn exercise(audit: &mut Audit) {
    costs(audit);
    types(audit);
    additive_land_type(audit);
    text_change(audit);
    color_set(audit);
    connive(audit);
    controlled_players_own_discard(audit);
    let name = "Transmutation Font";
    let mut t = Deal::new(&[name]).start(audit);
    t.resolve(name);
    t.activate(name, 0);
    t.pass();
    t.first(K::TokenChoice);
}

#[test]
fn paying_life_for_a_reflexive_trigger_precedes_target_selection() {
    let mut audit = Audit::default();
    let name = "Ambulatory Edifice";
    for pay in [false, true] {
        let mut t = Deal::new(&[name]).start(&mut audit);
        t.resolve(name);
        t.pass();
        assert_eq!(t.kind(), K::ResolutionLife);
        t.act(if pay {
            Action::PayResolutionLife
        } else {
            Action::DeclineResolutionLife
        });
        assert_eq!(t.game().state.players[0].life, if pay { 18 } else { 20 });
        if pay {
            assert_eq!(t.kind(), K::Targets);
            t.target_card(name);
            t.pass();
            assert_eq!(t.game().stats(t.id(name)).toughness, 1);
        } else {
            assert!(t.game().state.stack.is_empty());
        }
    }
}

fn costs(audit: &mut Audit) {
    const PAY: CardRules = spell(&[
        Instruction::may(1),
        Instruction::gain_life(1),
        MayPayGenericX {
            maximum: Some(AmountValue::Fixed(4)),
            skip: 1,
        },
        Instruction::gain_life(1),
        Instruction::may_pay(
            &[ResolutionCost {
                life: Some(AmountValue::Fixed(2)),
                ..ResolutionCost::FREE
            }],
            1,
        ),
        Instruction::draw(1),
    ]);
    let mut t = Deal::new(&["Opt"]).rules("Opt", &PAY).start(audit);
    t.resolve("Opt");
    t.act(Action::ChooseOptional { accept: true });
    t.act(Action::ChooseX { value: 3 });
    t.pick(|a| matches!(a, Action::PayResolutionMana { .. }));
    t.act(Action::PayResolutionLife);
}

fn additive_land_type(audit: &mut Audit) {
    const LAND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::your_permanent(2))),
            &[AddTargetBasicLandTypeUntilCleanup],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Highland Forest", "Shock"])
        .rules("Shock", &LAND)
        .start(audit);
    t.land("Highland Forest");
    t.cast("Shock", Some(t.target("Highland Forest")));
    t.pass();
    assert_eq!(t.kind(), K::ResolutionBasicLandType);
    t.act(Action::ChooseBasicLandType {
        land_type: BasicLandType::Swamp,
    });
    let land = t.id("Highland Forest");
    assert!(t.game().has_subtype(land, "Forest"));
    assert!(t.game().has_subtype(land, "Mountain"));
    assert!(t.game().has_subtype(land, "Swamp"));
}

fn text_change(audit: &mut Audit) {
    const CHANGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PERMANENT)),
            &[ChangeTargetTextUntilCleanup],
        ),
        ..CardRules::EMPTY
    };
    for choice in [
        Action::ReplaceColorWord {
            from: ChoiceColor::Green,
            to: ChoiceColor::Blue,
        },
        Action::ReplaceLandWord {
            from: BasicLandType::Forest,
            to: BasicLandType::Island,
        },
    ] {
        let mut t = Deal::new(&["Highland Forest", "Shock"])
            .rules("Shock", &CHANGE)
            .start(audit);
        t.land("Highland Forest");
        t.cast("Shock", Some(t.target("Highland Forest")));
        t.pass();
        assert_eq!(t.kind(), K::ResolutionTextChange);
        let land = t.id("Highland Forest");
        let changed = matches!(choice, Action::ReplaceLandWord { .. });
        t.act(choice);
        assert_eq!(t.game().has_subtype(land, "Island"), changed);
        assert_eq!(t.game().has_subtype(land, "Forest"), !changed);
        assert!(t.game().has_subtype(land, "Mountain"));
    }
}

fn types(audit: &mut Audit) {
    const NAME: CardRules = spell(&[
        ChooseColor,
        ChooseCardType,
        ChooseCardTypeFrom(&[
            CardTypeChoice::Creature,
            CardTypeChoice::Noncreature(NoncreatureCardType::Land),
        ]),
        ChooseCreatureType,
        ChooseNumberEachPlayerSacrificesCreatures {
            minimum: 0,
            maximum: 13,
        },
        ChooseNumberDestroyPowerAtLeast {
            minimum: 0,
            maximum: 10,
        },
        ChooseManaValueParityDestroyCreatures,
        DestroyAllOfChosenPermanentType(&[PermanentType::Artifact, PermanentType::Enchantment]),
        ChooseCardName { nonland: true },
    ]);
    const LAND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::your_permanent(2))),
            &[SetTargetBasicLandTypeUntilCleanup],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Petrified Hamlet", "Shock"])
        .rules("Opt", &NAME)
        .rules("Shock", &LAND)
        .start(audit);
    t.land("Petrified Hamlet");
    t.pass();
    t.first(K::LandCardName);
    t.cast("Shock", Some(t.target("Petrified Hamlet")));
    t.pass();
    t.first(K::ResolutionBasicLandType);
    t.resolve("Opt");
    for kind in [
        K::ResolutionColor,
        K::ResolutionCardType,
        K::ResolutionCardType,
        K::CreatureTypeChoice,
        K::SacrificeNumber,
        K::PowerThreshold,
        K::ManaValueParity,
        K::ResolutionPermanentType,
        K::CardName,
    ] {
        t.first(kind);
    }
}

fn connive(audit: &mut Audit) {
    const CHOOSE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::CREATURE,
                min: 2,
                max: 2,
            }),
            &[
                ChooseGrantKeywords {
                    subject: Subject::Targets,
                    choices: &[Keywords::FLYING, Keywords::TRAMPLE],
                },
                Instruction::connive(Subject::Targets, 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    const BODY: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Opt", "Grizzly Bears", "Hill Giant"])
        .rules("Opt", &CHOOSE)
        .rules("Grizzly Bears", &BODY)
        .rules("Hill Giant", &BODY)
        .start(audit);
    t.announce("Opt");
    t.target_card("Grizzly Bears");
    t.target_card("Hill Giant");
    t.pay();
    t.pass();
    t.first(K::KeywordChoice);
    t.first(K::ConniveOrder);
    t.first(K::EffectDiscard);
    t.first(K::EffectDiscard);
}

fn color_set(audit: &mut Audit) {
    const COLORS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[ChooseTargetColorsUntilEndTurn],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Grizzly Bears"])
        .rules("Opt", &COLORS)
        .start(audit);
    t.resolve("Grizzly Bears");
    let target = t.target("Grizzly Bears");
    t.cast("Opt", Some(target));
    t.pass();
    assert_eq!(t.kind(), K::ResolutionColors);
    t.act(Action::ChooseResolutionColors { colors: 0b11000 });
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).colors, 0b11000);
}

fn controlled_players_own_discard(audit: &mut Audit) {
    const CONTROL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[ControlTargetPlayerNextTurn],
        ),
        ..CardRules::EMPTY
    };
    const PROTECTED_LOOTER: CardRules = CardRules {
        activated: &[ability(&[Instruction::discard(1)])],
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentCausedDiscardAndSacrificeProhibited],
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Opt"])
        .other(&["Hill Giant"])
        .rules("Opt", &CONTROL)
        .rules("Hill Giant", &PROTECTED_LOOTER)
        .start(audit);
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    t.main_phase(2);
    t.activate("Hill Giant", 0);
    t.pass();
    assert_eq!(t.kind(), K::EffectDiscard);
    assert_eq!(t.game().actor(), Some(P0));
    assert_eq!(t.game().semantic_actor(), Some(P1));
    t.pick(|a| matches!(a, Action::Discard { .. }));
    assert_eq!(t.kind(), K::Priority);
}

#[test]
fn targeted_player_can_pay_for_and_retarget_a_resolving_spell_copy_in_a_fork() {
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Chain Lightning"])
        .other(&[STARTER])
        .start(&mut audit);
    t.cast("Chain Lightning", Some(Target::Player(P1)));
    t.act(Action::Pass);
    t.pick(|a| matches!(a, Action::ActivateMana { .. }));
    t.until(K::ResolutionMana);
    assert_eq!(t.game().actor(), Some(P1));
    t.act(Action::PayResolutionMana {
        payment: [0, 0, 0, 2, 0, 0],
    });
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(t.game().actor(), Some(P1));
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.game().state.stack[0].controller, P1);
    t.pass();
    assert_eq!(t.game().actor(), Some(P0));
    t.act(Action::DeclineResolutionMana);
    assert_eq!(t.game().state.players[0].life, 17);
    audit.check(&[K::ResolutionMana, K::EffectOptional, K::Retarget]);
}

#[test]
fn paid_random_graveyard_entry_replays_the_selection_and_its_delayed_return() {
    const RETURN: CardRules = spell(&[
        Instruction::mill(PlayerSet::Controller, 2),
        Instruction::may_pay(&[ResolutionCost::mana(ManaCost::BLACK)], 3),
        Instruction::CaptureEntryResult,
        Instruction::ReturnRandomGraveyardCreature {
            exile_on_exit: true,
        },
        Instruction::ScheduleEntryResultExile { own_end_step: true },
    ]);
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &RETURN)
        .top(&["Bear Cub", "Grizzly Bears"])
        .start(&mut audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::ResolutionMana);
    let before = t.game().state.rng;
    t.pick(|action| matches!(action, Action::PayResolutionMana { .. }));
    assert_ne!(t.game().state.rng, before);
    let delayed = &t.game().state.delayed_returns.as_ref().unwrap()[0].view;
    assert!(delayed.own_end_step);
    let entrant = t.game().object_view(delayed.returning.object.card);
    assert_eq!(entrant.reference, delayed.returning.object);
    assert_eq!(entrant.zone, Zone::Battlefield);
    assert!(entrant.exile_on_exit);
    drop(t);
    audit.check(&[K::ResolutionMana]);
}
