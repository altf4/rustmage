const ZOMBIE: Card = Card::from_catalogue_id(5258);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        ZOMBIE, 2,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        one(TargetRule::graveyard(0, TargetRelation::Any)),
        &[
            Instruction::exile_checking_type(CREATURE_KIND),
            Instruction::if_any_counted(1),
            Instruction::create_tokens(ZOMBIE, 1),
        ],
    )],
    ..CardRules::EMPTY
};
