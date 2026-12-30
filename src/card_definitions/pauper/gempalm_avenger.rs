const SOLDIERS: CreatureFilter = CreatureFilter::ANY.with_subtype("Soldier");
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfCycled,
        &[Instruction::affect_group(
            BattlefieldGroup::Creatures(&[SOLDIERS]),
            BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::FIRST_STRIKE,
            },
        )],
    )],
    activated: &[ActivatedAbility::cycling(ManaCost::with_symbols(
        2,
        &[ChoiceColor::White],
    ))],
    ..CardRules::EMPTY
};
