use crate::engine::temporary_tokens::TokenCleanup;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::CreateTokensThenCleanup {
            token: Card::from_catalogue_id(6010),
            amount: AmountValue::Fixed(1),
            attacking: false,
            cleanup: TokenCleanup::NextEndStepSacrifice,
        }],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::surveil(1)],
    )],
    ..CardRules::EMPTY
};
