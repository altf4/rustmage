// Authored from the pinned Oracle and XMage implementation; admission awaits validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamaged,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchDamageReceived(SearchSpec::to_battlefield(
                SearchFilter::Land,
                0,
                true,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
