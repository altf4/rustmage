use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const REANIMATION: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        once_per_turn: false,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL),
            Instruction::GrantEntryResultPermanentAbility(
                SelfGrantedAbilityKind::ExileOnLeavingBattlefield,
            ),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn reanimation_grants_an_exact_removable_departure_replacement_after_entry() {
    let source_def = Card::from_name("Gingerbrute").unwrap();
    let _rules = fixture_rules::activate(&[(source_def, &REANIMATION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, source_def, Zone::Battlefield);
        let creature = put(&mut game, player, "Serra Angel", Zone::Graveyard);
        let opposing = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
        let old = game.object_ref(creature);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(opposing),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        pay(&mut game);
        game.move_object(source, Zone::Exile);
        let before = game.snapshot();
        let mut failed_entry = game.clone();
        zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(Some(old)));
        settle(&mut failed_entry);
        zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|slot| slot.set(None));
        assert_eq!(failed_entry.object_view(creature).zone, Zone::Exile);
        assert!(
            failed_entry
                .observe(player)
                .self_granted_abilities
                .is_none()
        );

        game.restore(&before).unwrap();
        settle(&mut game);
        let exact = game.object_ref(creature);
        assert_ne!(exact, old);
        let rows = game.observe(player).self_granted_abilities.unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].recipient, exact);
        assert_eq!(rows[0].expires_turn, None);
        assert!(game.keywords(creature).contains(Keywords::FLYING));

        let mut removed = game.clone();
        let blank = put(&mut removed, player, "Witness Protection", Zone::Hand);
        cast(&mut removed, blank, Some(Target::Card(creature)));
        settle(&mut removed);
        removed.move_object(creature, Zone::Hand);
        assert_eq!(removed.object_view(creature).zone, Zone::Hand);

        game.move_object(creature, Zone::Hand);
        assert_eq!(game.object_view(creature).zone, Zone::Exile);
        game.move_object(creature, Zone::Battlefield);
        assert_ne!(game.object_ref(creature), exact);
        game.move_object(creature, Zone::Graveyard);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    }
}
