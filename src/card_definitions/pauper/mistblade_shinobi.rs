pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(TargetRule::permanent(
            CREATURE_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    activated: &[ActivatedAbility::ninjutsu(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Blue],
    ))],
    ..CardRules::EMPTY
};
