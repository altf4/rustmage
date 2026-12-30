const COUNT: AmountValue = AmountValue::MadnessXOr(3);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card::from_catalogue_id(5258),
                amount: COUNT,
                tapped: true,
            },
            Instruction::GainLife(PlayerSet::Controller, COUNT),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Madness,
        &[Instruction::OfferMadnessCastWithX(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Black, ChoiceColor::Black],
        ))],
    )],
    ..CardRules::EMPTY
};
