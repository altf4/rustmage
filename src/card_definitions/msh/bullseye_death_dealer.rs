// Resolution payment creates a distinct targetable reflexive trigger;
// the activated ability pays its mandatory union cost during announcement.
const PAYMENT: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::SacrificeOrDiscard { nonland: true },
    filter: SacrificeFilter::ARTIFACT,
};
const TARGETS: TargetPlan = one(TargetRule::Any);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::ChooseObjects {
                kind: PAYMENT.kind,
                players: PlayerSet::Controller,
                filter: PAYMENT.filter,
                amount: AmountValue::Fixed(1),
                optional_skip: Some(1),
            },
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TARGETS,
            program: &[Instruction::damage(2)],
        },
    ],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(PAYMENT),
            tap: true,
            ..ActivationCost::mana(generic(3))
        },
        TARGETS,
        &[Instruction::damage(2)],
    )],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Black])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
