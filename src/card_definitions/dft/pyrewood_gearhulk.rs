// The frozen other-creature group gains temporary stats/keywords; all prevention is disabled.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::affect_group(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            BattlefieldGroupEffect::Modify {
                power: 2,
                toughness: 2,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
            },
        ),
        Instruction::DamageCannotBePreventedThisTurn,
    ])],
    ..CardRules::EMPTY
};
