pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::YOUR_CREATURE),
        program: &[Instruction::Suspect {
            subject: Subject::Targets,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Sacrifice,
                    any: &[CostMatch::Suspected],
                },
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Black, ChoiceColor::Red],
            ))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -5, -5)],
    )],
    ..CardRules::EMPTY
};
