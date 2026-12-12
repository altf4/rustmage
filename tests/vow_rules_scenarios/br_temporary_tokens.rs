use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FACTORY: Card = Card::from_catalogue_id(5326);
const TOKEN: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::ManaSpent {
                minimum: 0,
                increment: false,
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::You,
                    filter: CastFilter::Noncreature,
                    ordinal: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateSquareTokenThenCleanup {
                token: FACTORY,
                size: AmountValue::ManaSpent,
                cleanup: temporary_tokens::TokenCleanup::NextEndStepExile { ability: 1 },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedBattlefieldObjects],
        },
    ],
    ..CardRules::EMPTY
};
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost {
                generic: 1,
                ..ManaCost::ZERO
            },
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn actual_paid_mana_sets_copiable_power_and_toughness_and_only_the_created_cohort_is_exiled() {
    let _rules = fixture_rules::activate(&[
        (FACTORY, &TOKEN),
        (Card::from_name("Bear Cub").unwrap(), &OBSERVER),
        (Card::Divination, &SPELL),
    ]);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    put(&mut root, p, "Doubling Season", Zone::Battlefield);
    let spell = put(&mut root, p, "Divination", Zone::Hand);
    for (action, size) in [
        (Action::AnnounceCast { card: spell }, 3),
        (
            Action::AnnounceCleave {
                card: spell,
                face: CastFace::Normal,
                flash_surcharge: false,
                origin: PaidCastOrigin::Ordinary,
            },
            1,
        ),
    ] {
        let mut game = root.clone();
        act(&mut game, action);
        pay(&mut game);
        settle(&mut game);
        let tokens: Vec<_> = game
            .observe(p)
            .objects
            .into_iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .collect();
        assert_eq!(tokens.len(), 2);
        for token in &tokens {
            assert_eq!((token.power, token.toughness), (size, size));
            assert!(
                token
                    .keywords
                    .contains(Keywords::FLYING.union(Keywords::HASTE))
            );
            let recipe = game.copiable_recipe(game.object_ref(token.id));
            assert_eq!(
                recipe.sampled_size.unwrap().base(),
                Stats {
                    power: size,
                    toughness: size
                }
            );
        }
        let unrelated = spawn(&mut game, p, FACTORY, Zone::Battlefield);
        game.move_object(source, Zone::Graveyard);
        game.begin_step(Step::End);
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        for token in tokens {
            assert_ne!(game.object_view(token.id).zone, Zone::Battlefield);
        }
        assert_eq!(game.object_view(unrelated).zone, Zone::Battlefield);
    }
}
