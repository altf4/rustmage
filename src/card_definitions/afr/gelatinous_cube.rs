pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OPPOSING_CREATURE,
            predicate: &TargetPredicate::WithoutSubtype("Ooze"),
        }),
        program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
        one(TargetRule::ManaValueExactly {
            base: &TargetRule::CreatureExiledUntilSourceLeaves,
            amount: AmountValue::ChosenX,
            value: None,
        }),
        &[
            Instruction::ActivationX,
            Instruction::PutExileTargetsIntoGraveyards,
        ],
    )],
    ..CardRules::EMPTY
};
