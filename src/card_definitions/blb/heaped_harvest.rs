// Direct typed behavior from complete pinned Oracle and XMage sources.
const SEARCH: &[Instruction] = &[
    Instruction::may(1),
    Instruction::search(SearchSpec::to_battlefield(SearchFilter::BasicLand, 1, true)),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(SEARCH),
        TriggeredAbility::untargeted(
            TriggerCondition::Sacrificed {
                filter: SacrificeFilter::SOURCE,
                own_turn: false,
            },
            SEARCH,
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::gain_life(3)],
    )],
    ..CardRules::EMPTY
};
