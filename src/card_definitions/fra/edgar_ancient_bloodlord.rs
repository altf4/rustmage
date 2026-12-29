// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::on_departure(
        DepartureRule {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
            ..DepartureRule::YOUR_OTHER_PERMANENT_DIES
        },
        &[Instruction::gain_life(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: CREATURE_KIND | PLANESWALKER_KIND,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::mana(generic(2))
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::MENACE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
