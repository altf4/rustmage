use crate::support::*;
use rustmage as _;
use rustmage_core::PermanentType;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreatureSubtype("Bear"),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::CopyCapturedSpell {
                count: SpellCopyCount::Fixed(1),
                retarget: false,
                modification: CapturedSpellModification::AddType(PermanentType::Artifact),
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn added_type_belongs_to_the_copied_creature_spell_and_its_copiable_token() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let original = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, original, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert!(!declined.state.objects.iter().any(|o| o.is_copy_token()));

    act(&mut game, Action::ChooseOptional { accept: true });
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    let id = copy.source.unwrap().id;
    assert_eq!(game.object_view(id).zone, Zone::Stack);
    assert_eq!(game.object_view(id).kinds & (1 | 16), 1 | 16);
    assert_eq!(game.object_view(original).kinds & 16, 0);
    assert!(game.stack_target_rule_matches(
        &game,
        TargetRule::YourSpellKinds { kinds: 16 },
        copy,
        player
    ));
    settle(&mut game);
    assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    assert!(game.object_view(id).is_token());
    assert_eq!(game.object_view(id).kinds & (1 | 16), 1 | 16);
    assert_eq!(
        game.copiable_recipe(game.object_ref(id)).kinds() & (1 | 16),
        1 | 16
    );
    assert_eq!(game.object_view(original).kinds & 16, 0);
    assert_eq!(
        game.state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_copy_token())
            .count(),
        1
    );
}
