// Only the cards in exile linked to this exact land can supply colors.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(3, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE_LINKED],
    }],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::LinkedExileCardColor)]),
    ],
    ..CardRules::EMPTY
};
