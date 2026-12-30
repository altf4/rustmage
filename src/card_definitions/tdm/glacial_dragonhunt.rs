// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(1),
            Instruction::MayDiscardNonlandReflexive(0),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::damage(3)],
    }],
    extras: &CardExtras {
        harmonize_cost: Some(ManaCost::with_symbols(
            4,
            &[ChoiceColor::Blue, ChoiceColor::Red],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
