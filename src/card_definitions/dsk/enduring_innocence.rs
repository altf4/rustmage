pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::LIFELINK,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::FilteredEntersBatchYou {
                predicate: EntryPredicate::CreaturePowerAtMost(2),
                other: true,
            }),
            &[Instruction::draw(1)],
        ),
        TriggeredAbility::on_departure(
            DepartureRule::SELF_DIES_AS_CREATURE,
            &[Instruction::ReturnSourceAsEnchantment],
        ),
    ],
    ..CardRules::EMPTY
};
