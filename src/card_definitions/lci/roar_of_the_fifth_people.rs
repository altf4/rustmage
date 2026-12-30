use crate::engine::SelfGrantedAbilityKind;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5327), 2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::GrantPermanentSelfAbility(
                SelfGrantedAbilityKind::ControlledPermanentTapMana {
                    kinds: CREATURE_KIND,
                    colors: colors::WHITE | colors::RED | colors::GREEN,
                },
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Dinosaur"),
                1,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::grant_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    subtype: Some("Dinosaur"),
                    ..BattlefieldFilter::YOURS
                }]),
                Keywords::DOUBLE_STRIKE.union(Keywords::TRAMPLE),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
