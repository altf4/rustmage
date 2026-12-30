// Complete Oracle behavior, checked against official release notes.
use crate::engine::SelfGrantedAbilityKind;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(1)),
            &[Instruction::EvolveSource {
                required: "Rogue",
                types: &["Ferengi", "Scout"],
                stats: Some(Stats {
                    power: 3,
                    toughness: 4,
                }),
                keywords: Keywords::NONE,
                ability: Some(0),
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(3)),
            &[
                Instruction::IfSubjectSubtype {
                    subject: Subject::Source,
                    subtype: "Scout",
                    skip: 3,
                },
                Instruction::EvolveSource {
                    required: "Scout",
                    types: &["Ferengi", "Officer"],
                    stats: None,
                    keywords: Keywords::NONE,
                    ability: None,
                },
                Instruction::GrantPermanentSelfAbility(
                    SelfGrantedAbilityKind::PlayLandFromGraveyard,
                ),
                Instruction::GrantPermanentSelfAbility(
                    SelfGrantedAbilityKind::AdditionalLandPlays(1),
                ),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfBecomesTapped),
        &[Instruction::surveil(2)],
    )],
    ..CardRules::EMPTY
};
