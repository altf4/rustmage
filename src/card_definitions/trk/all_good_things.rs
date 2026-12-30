// Oracle and official Star Trek release notes; no pinned XMage class exists.
const HAND_CARD: SacrificeFilter = SacrificeFilter {
    tokens: Some(false),
    ..SacrificeFilter::ANY
};
const DRAW_AND_LINK: &[Instruction] = &[
    Instruction::draw(2),
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::ExileFromHandLinked,
        players: PlayerSet::Controller,
        filter: HAND_CARD,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 1 }, DRAW_AND_LINK),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, DRAW_AND_LINK),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, DRAW_AND_LINK),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[
                Instruction::IfLinkedExileSharesCardType { skip: 1 },
                Instruction::gain_life(10),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
