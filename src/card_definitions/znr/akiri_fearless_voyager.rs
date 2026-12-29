pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttackPlayerWithEquippedCreatures,
        &[Instruction::draw(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White])),
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::UnattachEquipmentTapBearer(Keywords::INDESTRUCTIBLE),
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(1),
            optional_skip: Some(0),
        }],
    )],
    ..CardRules::EMPTY
};
