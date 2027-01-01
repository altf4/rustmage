pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::may_if(OptionalCondition::CanDraw, 2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    extras: &CardExtras {
        morph: Some(MorphSpec {
            mana: ManaCost::with_symbols(
                2,
                &[ChoiceColor::Black, ChoiceColor::Green, ChoiceColor::Blue],
            ),
            megamorph: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
