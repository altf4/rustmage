pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfBecomesTapped),
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::OtherControlledColoredCreatureTapTrigger {
                    colors: colors::BLUE,
                    ability: 0,
                },
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    required_kinds: ARTIFACT_KIND,
                    ..CreatureFilter::OTHER_YOURS
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
    ],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Blue),
                Instruction::AddCharacteristics {
                    subject: Subject::Targets,
                    addition: CharacteristicAddition {
                        card_types: ARTIFACT_KIND,
                        creature_types: &[],
                        colors: colors::BLUE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
