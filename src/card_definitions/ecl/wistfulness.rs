pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEntersManaSpent {
                color: 4,
                minimum: 2,
            },
            targets: one(TargetRule::opposing_permanent(
                ARTIFACT_KIND | ENCHANTMENT_KIND,
            )),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersManaSpent {
                color: 1,
                minimum: 2,
            },
            &[Instruction::draw(2), Instruction::discard(1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEvokedEnters,
            &[Instruction::SacrificeSourceByController],
        ),
    ],
    extras: &CardExtras {
        evoke_costs: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        cost_alternatives: &[
            ManaCost::with_symbols(3, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Green; 2]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Green]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
