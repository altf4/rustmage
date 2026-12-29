pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CreatureOrVehicle(CastRelation::Any)),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    artifact: true,
                    base: Some((4, 5)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
