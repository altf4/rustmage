pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(ENCHANTMENT_KIND),
            predicate: &TargetPredicate::WithoutSubtype("God"),
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
                Instruction::TransformSource,
            ],
        )
    }],
    ..CardRules::EMPTY
};
