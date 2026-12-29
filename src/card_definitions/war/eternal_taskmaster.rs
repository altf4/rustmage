// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(2, &[ChoiceColor::Black]),
                skip: 1,
            },
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
