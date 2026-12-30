// Complete Oracle body authored from the paired pinned XMage source.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            &[Instruction::EvolveSource {
                required: "Scout",
                types: &["Human", "Faerie", "Detective"],
                stats: None,
                keywords: Keywords::NONE,
                ability: Some(0),
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
            &[Instruction::EvolveSource {
                required: "Detective",
                types: &["Human", "Faerie", "Rogue"],
                stats: Some(Stats {
                    power: 3,
                    toughness: 2,
                }),
                keywords: Keywords::DOUBLE_STRIKE,
                ability: None,
            }],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    ..CardRules::EMPTY
};
