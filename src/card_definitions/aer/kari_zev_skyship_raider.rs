// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FIRST_STRIKE.union(Keywords::MENACE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensThenCleanup {
                token: Card::from_catalogue_id(17719),
                amount: AmountValue::Fixed(1),
                attacking: true,
                cleanup:
                    rustmage_card_types::engine::temporary_tokens::TokenCleanup::EndCombatExile {
                        ability: 1,
                    },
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
