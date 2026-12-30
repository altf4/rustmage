use crate::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(generic(7)),
        one(TargetRule::ARTIFACT),
        &[
            Instruction::CreateTargetCopyWithPermanentKeywordsAndCleanup {
                keywords: Keywords::HASTE,
                cleanup: TokenCleanup::NextEndStepExile { ability: 0 },
            },
        ],
    )],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::ExileDelayedBattlefieldObjects],
    )],
    ..CardRules::EMPTY
};
