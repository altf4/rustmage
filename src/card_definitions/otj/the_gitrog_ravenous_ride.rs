const KEYWORDS: Keywords = Keywords::TRAMPLE.union(Keywords::HASTE);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::ChooseSaddleRiders(SaddleRiderEffect::SacrificeOneForPower),
            Instruction::Draw(PlayerSet::Controller, AmountValue::SacrificedPower),
            Instruction::PutHandLands {
                maximum: AmountValue::SacrificedPower,
                tapped: true,
            },
        ],
    )],
    activated: &[ActivatedAbility::saddle::<1>()],
    ..CardRules::EMPTY
};
