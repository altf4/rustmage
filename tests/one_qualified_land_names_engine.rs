//! Qualified distinct land names gate an exact incarnation's lasting form.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const QUALIFIED_LANDS: StatValue = StatValue::DistinctBasicOrTypedLandNames(&["Gate"]);
const PERMANENT_FORM: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::StatAtLeast {
            value: QUALIFIED_LANDS,
            minimum: 3,
        },
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RemoveAbilities {
                subject: Subject::Source,
                duration: AnimationDuration::Permanent,
            },
            Instruction::animate(
                Subject::Source,
                &AnimationSpec {
                    artifact: true,
                    creature_types: AnimationCreatureTypes::Named(&["Phyrexian", "Construct"]),
                    base: Some((9, 9)),
                    keywords: Keywords::INDESTRUCTIBLE,
                    duration: AnimationDuration::Permanent,
                },
            ),
            Instruction::GrantToxic {
                subject: Subject::Source,
                amount: 9,
                duration: AnimationDuration::Permanent,
            },
        ],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn distinct_qualified_lands_unlock_a_lasting_form_with_new_abilities() {
    let tome = Card::from_name("Mazemind Tome").unwrap();
    let _rules = fixture_rules::activate(&[(tome, &PERMANENT_FORM)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
        let original = game.object_ref(source);
        for name in ["Forest", "Forest", "Island", "Terramorphic Expanse"] {
            put(&mut game, player, name, Zone::Battlefield);
        }
        put(
            &mut game,
            player.other(),
            "Orzhov Guildgate",
            Zone::Battlefield,
        );
        put(&mut game, player, "Orzhov Guildgate", Zone::Graveyard);
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        assert_eq!(game.stat_value(QUALIFIED_LANDS, original, player), 2);
        reject(&mut game, activate.clone());

        let gate = put(&mut game, player, "Orzhov Guildgate", Zone::Hand);
        act(&mut game, Action::PlayLand { card: gate });
        assert_eq!(game.stat_value(QUALIFIED_LANDS, original, player), 3);
        act(&mut game, activate.clone());
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_ref(source), original);
        assert!(game.is_creature(source));
        assert!(game.has_subtype(source, "Phyrexian"));
        assert!(game.has_subtype(source, "Construct"));
        assert_eq!(stats(&game, source), (9, 9));
        assert!(!game.printed_abilities_available(source));
        assert!(game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
        assert_eq!(game.object_view(source).toxic, 9);
        reject(&mut game, activate);

        game.move_object(source, Zone::Exile);
        game.move_object(source, Zone::Battlefield);
        assert_ne!(game.object_ref(source), original);
        assert!(!game.is_creature(source));
        assert_eq!(game.object_view(source).toxic, 0);
    }
}
