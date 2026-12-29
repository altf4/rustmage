pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[
            Instruction::MayPayMana {
                cost: generic(2),
                skip: 1,
            },
            Instruction::draw(1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        &[Instruction::create_tokens(Card(6078), 1)],
    )],
    ..CardRules::EMPTY
};
