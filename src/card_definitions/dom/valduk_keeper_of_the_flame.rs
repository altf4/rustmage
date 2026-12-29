use rustmage_core::engine::temporary_tokens::TokenCleanup;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTemporaryTokensThenCleanup {
                token: Card::from_catalogue_id(12122),
                amount: AmountValue::SourceAuraOrEquipmentCount,
                keywords: Keywords::NONE,
                cleanup: TokenCleanup::NextEndStepExile { ability: 1 },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedBattlefieldObjects],
        },
    ],
    ..CardRules::EMPTY
};
