// Direct Oracle behavior; the artifact count is sampled after token creation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::create_tokens(Card(5438), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(6)),
        &[
            Instruction::create_tokens(Card(5438), 1),
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
                power: 1,
                toughness: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
