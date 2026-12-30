pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility::PROWESS,
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTurnedFaceUp,
            &[
                Instruction::discard_hand(PlayerSet::Controller),
                Instruction::draw(3),
            ],
        ),
    ],
    extras: &CardExtras {
        disguise: Some(DisguiseSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Red]),
            alternatives: &[],
            modifier: DisguiseCostModifier::GenericReduction(StatValue::Count(
                CountFilter::in_your_graveyard(INSTANT_OR_SORCERY),
            )),
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
