pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::attack_with(3, AttackerFilter::Any),
        },
        &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(2, &[ChoiceColor::Red]),
                skip: 1,
            },
            Instruction::ReturnSourceTappedAttacking,
        ],
    )],
    ..CardRules::EMPTY
};
