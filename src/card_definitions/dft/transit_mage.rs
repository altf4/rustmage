// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::KindsManaValue {
                    kinds: ARTIFACT_KIND,
                    minimum: 4,
                    maximum: 5,
                },
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
