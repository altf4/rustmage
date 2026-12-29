// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksWhileSaddled,
            &[Instruction::search(SearchSpec::to_battlefield(
                SearchFilter::AllOf(&[
                    SearchFilter::Nonland,
                    SearchFilter::KindsManaValue {
                        kinds: PERMANENT_KINDS & !LAND_KIND,
                        minimum: 0,
                        maximum: 3,
                    },
                ]),
                1,
                false,
            ))],
        ),
    ],
    activated: &[ActivatedAbility::saddle::<4>()],
    ..CardRules::EMPTY
};
