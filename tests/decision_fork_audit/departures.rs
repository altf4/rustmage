use super::*;
use Instruction::*;

const BODY: CardRules = opener(3, 3);

pub(super) fn exercise(audit: &mut Audit) {
    {
        const MILL: CardRules = spell(&[Mill(PlayerSet::Controller, MillAmount::Fixed(1))]);
        let mut t = Deal::new(&["Opt", "Grizzly Bears"])
            .rules("Opt", &MILL)
            .rules("Grizzly Bears", &BODY)
            .top(&["Federation Resupply"])
            .start(audit);
        t.resolve("Opt");
        t.pick(|a| matches!(a, Action::AnnounceBeamMeUp { .. }));
        t.finish_payment();
    }
    {
        const TAP: CardRules = CardRules {
            activated: &[ActivatedAbility {
                cost: ActivationCost {
                    tap: true,
                    ..ActivationCost::ZERO
                },
                ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                    0, 0, 0, 0, 1, 0,
                ]))])
            }],
            ..BODY
        };
        let mut t = Deal::new(&["Scarlet Spider, Ben Reilly", "Grizzly Bears"])
            .rules("Grizzly Bears", &TAP)
            .start(audit);
        t.pick(|a| matches!(a, Action::ActivateMana { .. }));
        t.pick(|a| matches!(a, Action::AnnounceWebSlinging { .. }));
        t.finish_payment();
        t.pass();
    }
    optional_sacrifice(audit);
    sneak(audit);
    defenders(audit);
}

fn sneak(audit: &mut Audit) {
    const SNEAK: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        extras: &CardExtras {
            sneak_cost: Some(ManaCost {
                generic: 2,
                ..ManaCost::ZERO
            }),
            additional_cost: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    artifact_enchantment_or_token: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                },
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Bear Cub", "Grizzly Bears", "Hill Giant"])
        .rules("Bear Cub", &BODY)
        .rules("Grizzly Bears", &BODY)
        .rules("Hill Giant", &SNEAK)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    t.act(Action::Attack {
        card: t.id("Grizzly Bears"),
    });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    t.act(Action::FinishBlockers);
    t.mana();
    t.pick(|a| matches!(a, Action::AnnounceSneak { .. }));
    t.finish_payment();
}

fn defenders(audit: &mut Audit) {
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            starting_loyalty: 5,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const ATTACKER: CardRules = CardRules {
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfAttacks,
                targets: TargetPlan::NONE,
                program: &[GainLife(PlayerSet::Controller, 1)],
            },
            TriggeredAbility {
                condition: TriggerCondition::SelfAttacks,
                targets: TargetPlan::NONE,
                program: &[
                    Mobilize {
                        token: Card::DrakeToken,
                        amount: AmountValue::Fixed(1),
                    },
                    PutHandCreatureAttacking {
                        maximum: AmountValue::Fixed(2),
                    },
                ],
            },
        ],
        ..BODY
    };
    const BLINK: CardRules = on_creature(&[BlinkAttacking]);
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .other(&["The Eternal Wanderer"])
        .rules("The Eternal Wanderer", &WALKER)
        .rules("Grizzly Bears", &ATTACKER)
        .rules("Opt", &BLINK)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    t.act(Action::Attack {
        card: t.id("Grizzly Bears"),
    });
    t.act(Action::FinishAttackers);
    t.first(K::OrderTriggers);
    t.until(K::Mobilize);
    t.first(K::Mobilize);
    t.pick(|a| matches!(a, Action::PutHandCreature { .. }));
    t.first(K::HandDefender);
    t.mana();
    t.cast("Opt", Some(t.target("Bear Cub")));
    t.pass();
    t.first(K::EntryAttackingDefender);
}

fn optional_sacrifice(audit: &mut Audit) {
    const OFFER: CardRules = spell(&[
        ChooseObjects {
            kind: EffectChoiceKind::SacrificeAsCost,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 16,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 2,
            optional_skip: Some(1),
        },
        GainLife(PlayerSet::Controller, 2),
    ]);
    let mut t = Deal::new(&["Short Bow", "Swiftfoot Boots", "Opt", "Shock"])
        .rules("Opt", &OFFER)
        .rules("Shock", &OFFER)
        .start(audit);
    t.resolve("Short Bow");
    t.resolve("Swiftfoot Boots");
    let bow = t.game().object_ref(t.id("Short Bow"));
    let boots = t.game().object_ref(t.id("Swiftfoot Boots"));
    let life = t.game().state.players[0].life;
    for name in ["Opt", "Shock"] {
        t.resolve(name);
        assert_eq!(t.kind(), K::EffectChoice);
        t.act(Action::Sacrifice { object: bow });
        assert_eq!(t.kind(), K::EffectChoice);
        assert!(t.game().on_battlefield(bow.card));
        if name == "Opt" {
            t.act(Action::DeclineEffectPayment);
            assert!(t.game().on_battlefield(bow.card));
            assert_eq!(t.game().state.players[0].life, life);
        } else {
            t.act(Action::Sacrifice { object: boots });
            for object in [bow, boots] {
                assert_eq!(t.game().object_view(object.card).zone, Zone::Graveyard);
            }
            assert_eq!(t.game().state.players[0].life, life + 2);
        }
    }
}
