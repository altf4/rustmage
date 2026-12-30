pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::DistinctControlledCreaturePowers, 3),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::White])),
            &[
                Instruction::ChooseColor,
                Instruction::GrantChosenColorHexproof(Subject::Source),
                Instruction::CannotBeBlockedByChosenColor(Subject::Source),
            ],
        )
    }],
    ..CardRules::EMPTY
};
