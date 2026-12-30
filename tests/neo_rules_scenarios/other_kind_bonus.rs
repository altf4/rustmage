use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter {
                required_kinds: 32,
                ..CreatureFilter::OTHER_YOURS
            }],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn other_enchantment_creatures_follow_effective_type_and_controller() {
    let definition = Card::from_name("Enduring Curiosity").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &PROVIDER)]);
    let player = Player::P1;
    let mut g = scenario(player);
    let source = spawn(&mut g, player, definition, Zone::Battlefield);
    let ally = put(&mut g, player, "Enduring Innocence", Zone::Battlefield);
    let enemy = put(
        &mut g,
        player.other(),
        "Enduring Innocence",
        Zone::Battlefield,
    );
    let bear = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(
        g.stats(source),
        Stats {
            power: 4,
            toughness: 3
        }
    );
    assert_eq!(
        g.stats(ally),
        Stats {
            power: 3,
            toughness: 2
        }
    );
    assert_eq!(
        g.stats(enemy),
        Stats {
            power: 2,
            toughness: 1
        }
    );
    assert_eq!(
        g.stats(bear),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    let checkpoint = g.snapshot();
    g.apply_temporary_copy(
        g.object_ref(ally),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(
        g.stats(ally),
        Stats {
            power: 2,
            toughness: 2
        }
    );
    g.restore(&checkpoint).unwrap();
    g.change_controller(g.object_ref(source), player.other());
    assert_eq!(
        g.stats(ally),
        Stats {
            power: 2,
            toughness: 1
        }
    );
    assert_eq!(
        g.stats(enemy),
        Stats {
            power: 3,
            toughness: 2
        }
    );
    assert_eq!(
        g.stats(source),
        Stats {
            power: 4,
            toughness: 3
        }
    );
}
