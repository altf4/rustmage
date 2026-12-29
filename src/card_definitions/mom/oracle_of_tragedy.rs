pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrDies,
        &[Instruction::modal(&[
            SpellMode::untargeted(
                "Draw and then discard",
                &[Instruction::draw(1), Instruction::discard(1)],
            ),
            SpellMode {
                text: "Shuffle up to four cards of mana value at least three from your graveyard into your library",
                targets: TargetPlan::up_to(
                    4,
                    TargetRule::Object(ObjectTarget {
                        min_mana: 3,
                        ..ObjectTarget::YOUR_GRAVEYARD
                    }),
                ),
                program: &[Instruction::ShuffleGraveyardTargets {
                    library: ShuffleLibrary::Controller,
                    cards_group: 0,
                }],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
