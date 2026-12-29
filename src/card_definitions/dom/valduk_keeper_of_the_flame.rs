use rustmage_core::engine::temporary_tokens::TokenCleanup;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            &[Instruction::CreateTemporaryTokensThenCleanup {
                token: Card::from_catalogue_id(12122),
                amount: AmountValue::SourceAuraOrEquipmentCount,
                keywords: Keywords::NONE,
                cleanup: TokenCleanup::NextEndStepExile { ability: 1 },
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};
