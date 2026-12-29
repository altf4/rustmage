// Directly authored from the paired Oracle and pinned XMage sources.
const GESTALT_MODE: &[Instruction] = &[Instruction::DelayNextCreatureSpell { ability: 3 }];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::ExileTopPlayOnSourceLoreTurns],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, GESTALT_MODE),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, GESTALT_MODE),
        TriggeredAbility::untargeted(
            TriggerCondition::DelayedSpellCastCreature,
            &[Instruction::GrantCastSpellHaste],
        ),
    ],
    ..CardRules::EMPTY
};
