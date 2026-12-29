pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::YOUR_CREATURE,
            predicate: &TargetPredicate::Token,
        }),
        program: &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::cannot_be_blocked(Subject::Targets),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::White, ChoiceColor::Blue],
            ))
        },
        ..rustmage_card_types::engine::embalm::TEMPLATE
    }],
    ..CardRules::EMPTY
};
