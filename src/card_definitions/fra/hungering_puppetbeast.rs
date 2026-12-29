// Direct Oracle and pinned XMage behavior; gated pending rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5438),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: ARTIFACT_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::ChooseGrantKeywords {
                subject: Subject::Source,
                choices: &[Keywords::TRAMPLE, Keywords::HEXPROOF, Keywords::HASTE],
            },
        ],
    )],
    ..CardRules::EMPTY
};
